# algobase: recommendations and search

algobase is the owner's provider of recommendation and search algorithms. The project sends it a
**catalog** (items with typed attributes) and **events** (who did what to which item), trains a
**model** there, and asks for recommendations or search results over HTTP. Ranking code never
lives in this project: it shapes its data to the algobase contract and calls the provider.

This project talks to it through `crates/algobase-client` (package `algobase-client`), in
**provider mode**. Read this page before you design a table that holds things users browse, buy,
watch or read, or anything they do with them: shape that data for algobase from day one.

## Configuration

| Key                | Meaning                                                                          |
| ------------------ | -------------------------------------------------------------------------------- |
| `ALGOBASE_URL`     | Base URL of the provider (default `http://localhost:8717`).                      |
| `ALGOBASE_API_KEY` | A personal API key (`sk-…`) of the provider account. Secret: never log or return it. |
| `ALGOBASE_PROJECT` | Id of the project at the provider: its catalog, events and models.               |

Create the project and the key in the provider's web app (or `POST /api/projects` there), then
put both into `.env`. The provider is a fixed host from `.env`, so the client uses `ctx.http`,
not `ctx.outbound`.

## Shape the data

**Items.** One item per thing that can be recommended or found (a product, a post, a video, a
document): `{"id", "attrs"?, "createdMs"?}`.

- `id` is this project's own primary key of the row (UUID v7 from `app_core::new_id()`), never a
  title or a slug: events and results refer to it.
- `attrs` are typed values. Declare every attribute once in the provider project's **catalog
  schema** with its kind, so uploads are validated:
  - `keyword` (one exact value: category, brand, language) and `keyword_list` (tags, genres):
    filterable;
  - `number` (price, year): filterable by range; `bool` (in stock): filterable;
  - `text` (title, description): searched; list the searched ones with a weight in
    `searchFields` (e.g. `title: 3, description: 1`).
- `createdMs` (Unix ms) when the item appeared, for freshness.
- Keep attribute names camelCase and stable. Plan a column per attribute you will want to
  filter, boost or search by; derive the item from the row in one function (`to_item`), so the
  shape lives in one place.

**Events.** One event per interaction: `{"user", "item", "kind", "tsMs", "value"?}`.

- `user` is the account id (`caller.user_id`) or a stable anonymous id for visitors.
- `item` is the item id above; events on items the provider does not know are skipped.
- `kind` is a short verb you keep stable: `view`, `click`, `cart`, `purchase`, `rating`,
  `like`, `hide`. Send every kind; the provider project's **event weights** decide what each is
  worth (`{"weights": {"purchase": 5, "view": 1, "hide": 0}, "default": 1}`; weight 0 = seen
  but no signal, so `excludeSeen` still hides it).
- `tsMs` is when it happened (Unix ms, `app_core::now_ms()`); `value` an optional strength (the
  rating, a watch share).
- Store events in this project too (an append-only table) when the product needs them; send
  them from the service that records them.

The catalog schema and the weights are set once per provider project (its web app, or
`PATCH /api/projects/{id}` with `{schema, weights}`). Changing either makes every model stale.

## When to send and when to refit

- **Items:** upsert when a row is created or changed (same id replaces), remove when it is
  deleted or hidden. On first connection, upload the whole catalog (`upsert_items` splits it
  into calls of 1000).
- **Events:** send as they happen, or batch them every few seconds from a background task
  started in `build(ctx)` (`send_events` splits into calls of 5000). Send items before their
  events.
- **Refit** (`fit`): after the first upload, then on a schedule that matches how fast the data
  changes (e.g. nightly), and whenever a call answers 409 (`AlgobaseError::needs_model()`: no
  ready model, or a stale one after a schema or weights change). New events change a user's
  history at once; similarities change at the next fit. Training runs at the provider; poll
  `model(id)` until `ready`. The first ready model of a task becomes active by itself.
- Algobase calls never block a user's request path on failure: when the provider is down or not
  configured, fall back (latest or popular items from this project's database) and log the
  error, never the key.

## Pick an algorithm

Do not guess: read the provider's catalog. `GET {ALGOBASE_URL}/api/algorithms` (public) lists
every algorithm's manifest (task, data requirements, cost, `useWhen`/`avoidWhen`) with its
evaluation reports; `GET /api/algorithms/{id}` adds its full spec (what it does, the data it
needs, parameters, examples). `GET /api/schemas` gives the JSON Schemas of the contract types.
An AI agent can use the provider's MCP endpoint instead: `POST {ALGOBASE_URL}/api/mcp` (signed
in with the same bearer key) with the tools `list_algorithms`, `get_algorithm`, `get_schemas`,
`list_projects`, `recommend`, `search`.

Rules of thumb (confirm them in the specs): `popularity` for a baseline and anonymous users,
`item-item` or `ease` for personal "because you viewed" results once there are about a thousand
events, `bm25` for full-text search over `text` attributes (no events needed).

## Provider mode: the client

The crate is a workspace member (`crates/*`). To use it in a service, add
`algobase-client = { path = "crates/algobase-client" }` to `[workspace.dependencies]` of the root
`Cargo.toml` and `algobase-client.workspace = true` to the service's `Cargo.toml`.

```rust
use algobase_client::{AlgobaseClient, AlgobaseConfig, Event, Item, RankOptions, RecommendRequest};

// In build(ctx): keep it in the service state; `None` runs the service without algobase.
let algobase: Option<AlgobaseClient> = AlgobaseConfig::from_lookup(|key| ctx.config.var(key))
    .map(|config| AlgobaseClient::new(config, ctx.http.clone()))
    .inspect_err(|err| tracing::warn!(%err, "algobase is off"))
    .ok();

// Catalog and events (in the logic module, with `client` from `algobase`).
client.upsert_items(&[Item::new(&row.id).attr("title", row.title.as_str()).attr("price", row.price)]).await?;
client.send_events(&[Event::new(&caller.user_id, &row.id, "view", app_core::now_ms())]).await?;

// Results: ids (and with `expand` the items) to join with this project's rows.
let ranked = client.recommend(&RecommendRequest::for_user(&caller.user_id), &RankOptions::default()).await?;
```

- Methods: `upsert_items`, `remove_items`, `send_events`, `recommend`, `search`, `fit`, `model`.
  Request and answer types are in `crates/algobase-client/src/types/`; rules (filters, boosts,
  diversity, `excludeSeen`) are data in `Rules`.
- Recommend and search answers may carry `warnings` (`[{code, attr?}]`, empty when the provider
  sends none): the request was answered, but something in it was ignored, e.g. a rule on an
  attribute the catalog schema does not declare. Log them (`Ranked::warnings`) and fix the
  request or the schema; never show them to users.
- Errors are `AlgobaseError`: `Api { status, code, message }` carries the provider's
  `{"error": {"code", "message"}}`; map it to an `ApiError` in the handler (usually a fallback
  or `unavailable`), never pass the provider's message to users as is.
- Tests replace the provider with `wiremock` (`AlgobaseConfig::new(&server.uri(), …)`).

## Embed mode

algobase also exists as a Rust crate (`algobase`) that fits and serves models inside the
process, with the same contract types. It is not published to a registry yet: use provider mode
here, and switch to embed mode only when the owner says so (each algorithm's spec has an "Embed"
section showing it).
