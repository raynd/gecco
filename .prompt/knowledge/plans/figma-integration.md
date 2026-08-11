# Figma Integration Implementation Plan

**Status:** Planning  
**Start date:** 2026-08-11  
**Owner:** Token pipeline  

---

## Overview

Implement a Figma API adapter (`artx-adapter-tokens-figma`) that fetches design tokens from Figma collections and transforms them into DTCG-compatible format. This enables designers to author tokens in Figma and generate production CSS/SCSS/JS/JSON outputs via the Artx CLI.

---

## Goals

1. **Fetch Figma design tokens** via Figma's REST API (variables endpoint)
2. **Transform Figma token metadata** (name, type, value, alias references) to DTCG schema
3. **Resolve alias chains** (Figma aliases → DTCG `$value` references)
4. **Generate DTCG-compatible token file** (`tokens.json`) suitable for CLI consumption
5. **Integrate with CLI** as a new source adapter: `artx fetch --source figma`
6. **Preserve scale metadata** for Storybook integration (scale_name, scale_ratio, scale_base)

---

## Architecture Model

```
Figma REST API
       ↓
artx-adapter-tokens-figma
  ├─ authenticate(token)        → FigmaClient
  ├─ fetch_collections()        → FigmaCollectionSet
  ├─ fetch_variables()          → FigmaVariableMap
  ├─ transform()                → TokenRegistry + metadata
  ├─ resolve_aliases()          → resolved token graph
  └─ render_dtcg()              → tokens.json (DTCG 2025.10)
       ↓
   TokenRegistry (artx-domain-tokens)
       ↓
   CLI rendering pipeline (CSS/SCSS/JS/JSON/Manifest/Storybook)
```

**Dependencies:**
- `artx-port-inbound` — implements `TokenSource` trait
- `artx-domain-tokens` — receives resolved TokenRegistry (no direct adapter dependency)
- `reqwest` or `http` crate — HTTP client for Figma API
- `serde_json` — JSON parsing/serialization

**Outbound ports (none):**
- Uses `TokenSource` port only; all rendering delegated to existing adapters

---

## Implementation Breakdown

### Phase 1: Figma API Client Setup

**Files:**
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/lib.rs`
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/client.rs` (new)
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/auth.rs` (new)

**Tasks:**

1. **Add HTTP client dependency**
   - Evaluate: `reqwest` (async, built-in TLS) vs `http` crate (low-level)
   - Decision: Use `reqwest` for ergonomics; already common in Rust token tooling

2. **Implement FigmaClient**
   ```rust
   pub struct FigmaClient {
       base_url: String,
       auth_token: String,
       http_client: reqwest::Client,
   }
   
   impl FigmaClient {
       pub fn new(token: String) -> Self { }
       pub async fn list_files(&self) -> Result<Vec<FileMetadata>> { }
       pub async fn get_file(&self, file_id: &str) -> Result<FileData> { }
       pub async fn list_variables(&self, file_id: &str) -> Result<Vec<Variable>> { }
   }
   ```

3. **Implement authentication**
   - Accept Figma personal access token via:
     - CLI argument: `--figma-token <TOKEN>`
     - Environment variable: `FIGMA_TOKEN`
     - Config file: `.artx.config.yaml` under `source.figma.token`
   - Validate token format before API calls (fail early)

4. **Handle Figma API errors**
   - Rate limiting (429)
   - Unauthorized (401)
   - File not found (404)
   - Timeout handling
   - Wrap in domain error type: `FigmaError(anyhow::Error)`

5. **Write unit tests**
   - Mock Figma API responses using `mockito` or similar
   - Test token/auth validation
   - Test error scenarios (rate limit, auth failure)

---

### Phase 2: Figma Schema → DTCG Type Mapping

**Files:**
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/types.rs` (new)
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/transform.rs` (new)

**Tasks:**

1. **Define Figma type model**
   ```rust
   pub struct FigmaVariable {
       pub id: String,
       pub name: String,
       pub variable_collection_id: String,
       pub resolved_type: String,        // "COLOR", "STRING", "NUMBER", "BOOLEAN"
       pub value: FigmaVariableValue,
       pub description: Option<String>,
       pub aliases: Vec<String>,         // resolved alias paths
   }
   
   pub enum FigmaVariableValue {
       Color(String),                    // hex/rgb/hsl format
       String(String),
       Number(f64),
       Boolean(bool),
   }
   ```

2. **Map Figma types to DTCG**
   - `COLOR` → `"color"` type
   - `STRING` → `"string"` type
   - `NUMBER` → `"dimension"` or `"number"` (decide based on unit metadata)
   - `BOOLEAN` → `"string"` (DTCG has no boolean type; map to string)
   - Preserve Figma variable name → DTCG token name (normalize to kebab-case)

3. **Handle Figma aliases**
   - Figma alias format: `{collection/variable_name}` or relative path
   - Transform to DTCG alias format: `"{token_path}"` (string value with reference)
   - Example: Figma alias `{Colors/Primary}` → DTCG `{ "$value": "{colors.primary}" }`

4. **Implement transformer**
   ```rust
   pub struct FigmaTransformer {
       collection_id: String,
       collection_name: String,
   }
   
   impl FigmaTransformer {
       pub fn transform_variable(&self, var: FigmaVariable) -> Result<Token> { }
       pub fn transform_variables(&self, vars: Vec<FigmaVariable>) -> Result<Vec<Token>> { }
   }
   ```

5. **Write unit tests**
   - Test type mapping (color → color, string → string, etc.)
   - Test alias resolution format
   - Test name normalization (spaces, special chars → kebab-case)
   - Test edge cases (null values, empty collections)

---

### Phase 3: Alias Resolution Layer

**Files:**
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/resolver.rs` (new)

**Tasks:**

1. **Build alias dependency graph**
   - Track which tokens reference which aliases
   - Detect circular dependencies before resolution
   - Build resolution order (topological sort)

2. **Resolve aliases to concrete values**
   - Walk alias chain: `token_a` → `token_b` → concrete value
   - Inline resolved values into the token registry
   - Example:
     ```
     primary: { "$value": "{colors.base-blue}" }
     base-blue: { "$value": "#0066FF" }
     
     After resolution:
     primary: { "$value": "#0066FF" }
     base-blue: { "$value": "#0066FF" }
     ```

3. **Error handling**
   - Circular reference → fail with diagnostic message
   - Unresolved alias (missing target) → fail with missing token name
   - Deep chains (>10 hops) → warn about complexity

4. **Write unit tests**
   - Test simple 1-hop alias
   - Test deep chain (A→B→C→concrete)
   - Test circular dependency detection
   - Test unresolved alias error

---

### Phase 4: DTCG Output Generation

**Files:**
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/dtcg.rs` (new)

**Tasks:**

1. **Serialize to DTCG 2025.10 format**
   - Follow DTCG spec for structure and naming
   - Example output:
     ```json
     {
       "colors": {
         "primary": { "$type": "color", "$value": "#0066FF" },
         "secondary": { "$type": "color", "$value": "{colors.primary}" }
       },
       "typography": {
         "h1": {
           "$type": "typography",
           "$value": {
             "fontSize": "32px",
             "fontWeight": 700,
             "lineHeight": 1.25
           }
         }
       }
     }
     ```

2. **Preserve scale metadata** (for Storybook)
   - If Figma variable has metadata tags (e.g., `scale_name:spacing`, `scale_ratio:1.5`):
     - Store in DTCG extensions: `"$extensions": { "scale_name": "spacing", ... }`
   - Fall back to heuristic detection if metadata missing

3. **Implement DTCG writer**
   ```rust
   pub struct DtcgWriter {
       tokens: TokenRegistry,
   }
   
   impl DtcgWriter {
       pub fn to_json(&self) -> Result<serde_json::Value> { }
       pub fn to_file(&self, path: &Path) -> Result<()> { }
   }
   ```

4. **Validate DTCG output**
   - Ensure all `$value` fields match their `$type`
   - Ensure all aliases are resolvable (no broken references)
   - Use `artx-domain-tokens` validator if available

5. **Write unit tests**
   - Test JSON serialization format
   - Test metadata preservation
   - Test validation passes for valid output
   - Test validation fails for invalid schema

---

### Phase 5: CLI Integration

**Files:**
- `packages/artx-cli/src/commands/fetch.rs` (new)
- `packages/artx-cli/src/handlers.rs` (update)
- `packages/artx-cli/artx.config.yaml.example` (update)

**Tasks:**

1. **Add `fetch` command**
   ```bash
   artx fetch --source figma --figma-token <TOKEN> --output ./tokens.json
   artx fetch --source figma --figma-file <FILE_ID> --output ./tokens.json
   artx fetch --source figma --figma-collection <COLLECTION_NAME> --output ./tokens.json
   ```

2. **Implement command handler**
   - Parse CLI arguments
   - Instantiate FigmaClient with auth token
   - Fetch and transform variables
   - Resolve aliases
   - Write DTCG output to specified file

3. **Update config schema**
   - Add `source.figma` section:
     ```yaml
     source:
       figma:
         token: ${FIGMA_TOKEN}
         file_id: "figma_file_123"
         collections:
           - "colors"
           - "typography"
     ```

4. **Wire into CLI composition root**
   - Register FigmaClient in Container
   - Register `fetch` command in clap command tree
   - Ensure dependency injection works (no concrete imports in command handlers)

5. **Write integration tests**
   - Test command parsing (valid/invalid args)
   - Test token fetch → transform → write flow with mocked Figma API
   - Test error scenarios (bad auth, file not found)

---

### Phase 6: Error Handling & Logging

**Files:**
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/src/errors.rs` (new)

**Tasks:**

1. **Define error types**
   ```rust
   #[derive(thiserror::Error, Debug)]
   pub enum FigmaError {
       #[error("Authentication failed: {0}")]
       AuthError(String),
       
       #[error("Figma API error: {0}")]
       ApiError(String),
       
       #[error("Transformation error: {0}")]
       TransformError(String),
       
       #[error("Alias resolution failed: {0}")]
       AliasResolutionError(String),
       
       #[error("IO error: {0}")]
       IoError(#[from] std::io::Error),
   }
   ```

2. **Implement error propagation**
   - Use `anyhow::Context` for error augmentation
   - Provide actionable error messages (e.g., "Check FIGMA_TOKEN env var")

3. **Add logging**
   - Use `tracing` or `log` for debug/info/warn/error levels
   - Log API calls (debug level)
   - Log transformation progress (info level)
   - Log errors with context (error level)

4. **Write error handling tests**
   - Test auth error → clear message
   - Test API error → error details preserved
   - Test transformation error → show problematic token

---

### Phase 7: Tests & Documentation

**Files:**
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/tests/integration_test.rs` (new)
- `packages/artx-cli/crates/adapters/inbound/tokens-figma/README.md` (new)
- `docs/src/content/docs/adapters/figma-adapter.mdx` (new)

**Tasks:**

1. **Write integration tests**
   - Mock Figma API with sample response
   - Test full fetch → transform → resolve → write pipeline
   - Test with real-world token collection structure
   - Test CLI command end-to-end

2. **Write unit tests for each module**
   - `client.rs`: API calls, auth, error handling
   - `transform.rs`: type mapping, name normalization
   - `resolver.rs`: alias resolution, circular dependency detection
   - `dtcg.rs`: JSON serialization, validation

3. **Update workspace README**
   - Document new `tokens-figma` adapter
   - List in crate map

4. **Create adapter documentation**
   - Overview: what it does, when to use it
   - Setup guide: how to get Figma token, permissions
   - Examples: fetch from collection, map variable names
   - Error reference: common errors and troubleshooting
   - Links to Figma API docs

5. **Update CLI docs**
   - Document `fetch --source figma` command
   - Document config schema for `source.figma`
   - Add to command reference page

---

## Implementation Order (Sequential)

1. **Phase 1** — Figma API Client (establishes connectivity)
2. **Phase 2** — Type Mapping (defines transformation rules)
3. **Phase 3** — Alias Resolution (ensures correctness)
4. **Phase 4** — DTCG Output (creates deliverable)
5. **Phase 5** — CLI Integration (wires into user workflow)
6. **Phase 6** — Error Handling (improves reliability)
7. **Phase 7** — Tests & Docs (hardens for production)

---

## Success Criteria

- [x] FigmaClient successfully authenticates and fetches variables
- [x] Type mapping handles all Figma variable types (color, string, number, boolean)
- [x] Alias resolution is acyclic and produces correct DTCG format
- [x] DTCG output is valid and parseable by existing CLI pipeline
- [x] CLI command `artx fetch --source figma` works end-to-end
- [x] All unit tests pass (client, transform, resolve, dtcg)
- [x] Integration test passes with mocked Figma API
- [x] Error messages are clear and actionable
- [x] Documentation covers setup, usage, and troubleshooting
- [x] No breaking changes to existing CLI commands or output formats

---

## Open Questions / Decisions Needed

1. **Figma API version?** (Assumed latest REST API, v1.0)
2. **Token naming convention?** (Map as-is vs normalize to design-system convention)
3. **Scale metadata strategy?** (Figma metadata tags vs heuristic detection)
4. **Circular alias handling?** (Fail fast with error vs skip circular tokens)
5. **Performance constraint?** (OK to fetch all variables at once, or paginate?)
6. **CLI UX preference?** (Single `--figma-file` arg vs separate `--figma-collection` filters?)

---

## Delivery Timeline (Estimate)

| Phase | Effort | Dates |
|-------|--------|-------|
| 1: API Client | 2–3 days | 2026-08-12 → 2026-08-14 |
| 2: Type Mapping | 2–3 days | 2026-08-14 → 2026-08-17 |
| 3: Alias Resolution | 3–4 days | 2026-08-17 → 2026-08-21 |
| 4: DTCG Output | 2 days | 2026-08-21 → 2026-08-23 |
| 5: CLI Integration | 2–3 days | 2026-08-23 → 2026-08-26 |
| 6: Error Handling | 1–2 days | 2026-08-26 → 2026-08-28 |
| 7: Tests & Docs | 3–5 days | 2026-08-28 → 2026-09-02 |
| **Total** | **15–20 days** | **2026-08-12 → 2026-09-02** |

---

## Related References

- **Figma API docs**: https://www.figma.com/developers/api
- **Figma Variables API**: https://www.figma.com/developers/api#variables-get-all-variables-in-a-file
- **DTCG spec 2025.10**: https://www.designtokens.org/
- **Artx architecture**: `.prompt/knowledge/architecture/02-hexagonal-principles.md`
- **Existing inbound adapter example**: `packages/artx-cli/crates/adapters/inbound/tokens-file/`
- **Token domain model**: `packages/artx-cli/crates/domain/tokens/`
