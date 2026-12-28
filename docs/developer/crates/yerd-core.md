# yerd-core

`yerd-core` is the foundation of the Yerd workspace. It holds the **pure domain
model** - the validated value types that describe PHP versions, sites, and TLDs
- and the **host→site routing** algorithm that maps an incoming HTTP `Host:`
header to a registered site. Every other crate in the workspace depends on it,
directly or transitively.

The crate's defining property is its purity: **no I/O, no async, no internal
`yerd-*` dependencies, and `unsafe` is forbidden at the crate level.** Side
effects (reading config files, spawning processes, touching the filesystem or
the network) live behind traits in adapter crates such as
[`yerd-platform`](./yerd-platform). That separation is what lets the domain
logic be exhaustively unit-tested without mocks, and lets the same types travel
across the IPC boundary unchanged. See the [Crates Overview](../crates) for how
this fits the wider workspace, and the [IPC Protocol](../ipc-protocol) page for
the shared wire types these definitions pin.

## Crate metadata

```toml
[package]
name        = "yerd-core"
description = "Pure domain model and host→site routing for Yerd."

[dependencies]
serde     = { workspace = true }
thiserror = { workspace = true }
psl       = { workspace = true }

[dev-dependencies]
serde_json = { workspace = true }
serde_test = { workspace = true }
toml       = { workspace = true }
```

The only runtime dependencies are `serde` (for wire serialisation),
`thiserror` (for the error enum) and `psl` (the compiled-in Public Suffix List
behind `folder_site_name` / `parked_folder_site_name`; pure and `no_std`). There are no internal dependencies - this is
the bottom of the dependency graph. The crate root opens with:

```rust
#![forbid(unsafe_code)]
```

`unsafe_code` is also forbidden workspace-wide (`[workspace.lints.rust]
unsafe_code = "forbid"`), so the crate-level attribute is belt-and-braces.

## Module map

The crate splits into focused modules; only a curated surface is re-exported
from `lib.rs`:

```rust
pub mod detect;
mod domain;
mod error;
mod host;
mod net;
pub mod network;
mod php;
pub mod php_directives;
pub mod php_extensions;
pub mod php_pool;
pub mod php_settings;
mod proxy;
mod response_header;
mod route_rule;
mod router;
pub mod service_directives;
mod site;
mod tld;

pub use detect::{detect, Detection, ProjectSignals};
pub use domain::{choose_primary, effective_domains, Domain};
pub use error::{CoreError, PhpVersionErrorReason, SiteNameErrorReason, TldErrorReason, /* … */};
pub use net::is_lan_source;
pub use php::{PhpVersion, FIRST_SUPPORTED_MINOR};
pub use php_directives::{DirectiveError, DirectiveNameErrorReason};
pub use php_extensions::{ExtError, NameErrorReason, PathErrorReason};
pub use php_pool::{PoolNameErrorReason, PoolSettingError, PoolValueErrorReason};
pub use php_settings::{PhpSettingError, ValueErrorReason};
pub use proxy::{match_rule, validate_proxy_name, ProxyRule, ProxySite, UpstreamTarget};
pub use response_header::ResponseHeader;
pub use route_rule::RouteRule;
pub use router::{Route, RouterConfig, SiteRouter};
pub use site::{
    folder_site_name, normalize_site_name, parked_folder_site_name, slugify_site_name, Site,
    SiteKind,
};
pub use tld::Tld;
```

| Module               | Visibility    | Responsibility                                            |
| -------------------- | ------------- | --------------------------------------------------------- |
| `error`              | re-exported   | `CoreError` + the typed `*Reason` sub-enums               |
| `php`                | re-exported   | `PhpVersion` `(major, minor)` value type                  |
| `site`               | re-exported   | `Site` / `SiteKind` + name normalisation/slugification + folder-name suffix stripping |
| `tld`                | re-exported   | `Tld` validated DNS-suffix newtype                        |
| `domain`             | re-exported   | `Domain` sub-part + `effective_domains` / `choose_primary` algebra |
| `proxy`              | re-exported   | whole-host proxies + path-prefix rules (`match_rule`)     |
| `response_header`    | re-exported   | `ResponseHeader` - a validated per-site custom response header |
| `route_rule`         | re-exported   | `RouteRule` - a path prefix resolved to a file inside the site |
| `router`             | re-exported   | `RouterConfig` + `SiteRouter` (the resolve algorithm)     |
| `net`                | re-exported   | `is_lan_source` - whether a peer address is LAN, not loopback |
| `php_settings`       | `pub mod`     | managed PHP ini directives + value validation             |
| `php_directives`     | `pub mod`     | free-form per-version ini directives (shape checks + reserved names) |
| `php_extensions`     | `pub mod`     | custom `.so` extension registry validation                |
| `php_pool`           | `pub mod`     | FPM pool-block settings (`max_children`) + the built-in default |
| `service_directives` | `pub mod`     | free-form service config overrides: dialects, rendering, `scan_local` |
| `detect`             | `pub mod`     | pure web-root detection (`ProjectSignals` → `Detection`)  |
| `host`               | `pub(crate)`  | `Host:` header normalisation, consumed only by `resolve`  |

The `pub mod`s are reached through their path (`yerd_core::php_settings::validate_value(...)`)
with only their error types re-exported at the root; `host` is deliberately
crate-private - only `SiteRouter::resolve` consumes it.

## `PhpVersion`

A PHP `major.minor` pair. Both fields are `pub`, but the constructor that
accepts user input is `FromStr` - `new` is unchecked and intended for code
constructing known-good versions.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PhpVersion {
    pub major: u8,
    pub minor: u8,
}

impl PhpVersion {
    #[must_use]
    pub const fn new(major: u8, minor: u8) -> Self { /* ... */ }
}
```

Deriving `Ord` on `(major, minor)` gives **numeric**, not lexicographic,
ordering: `(8, 9) < (8, 10) < (8, 99)`. `Display` emits the dotted form
(`"8.3"`).

### Parsing

`FromStr` (and therefore `Deserialize`) runs a pinned three-step algorithm:

1. **Leading-byte classification.** A non-ASCII first byte (letter, emoji,
   zero-width space, CJK) is rejected uniformly as `UnsupportedPrefix`. An ASCII
   letter is only accepted if the first three bytes are a case-insensitive
   `"php"` and nothing alphabetic follows - so `"php8.3"`, `"PHP8.3"`,
   `"Php8.3"` parse, but `"phpa8.3"`, `"v8.3"`, `"py8.3"` are
   `UnsupportedPrefix`. Anything else (digit, punctuation, whitespace) passes
   through to step 2.
2. **Shape.** `rest` must match `DIGIT+ "." DIGIT+`. A missing `.` is
   `MissingMinor`; an empty side or any non-digit byte is `NonNumeric`.
3. **Range.** Parts are parsed as `u16` so overflow is classified uniformly:
   `major ∈ 5..=9` else `MajorOutOfRange`; `minor ∈ 0..=99` else
   `MinorOutOfRange`; values ≥ 65536 that overflow `u16` are `NonNumeric`.

Parsing is total and never panics on multibyte input - the algorithm operates
on bytes and only does char-boundary-safe slicing. Round-tripping is
canonicalising: `"8.00"` parses to `(8, 0)` and displays as `"8.0"`.

### Serde shape

`PhpVersion` serialises as a **string** via `collect_str`, and deserialises
through a custom visitor that rejects JSON numbers and ints:

```rust
assert_tokens(&PhpVersion::new(8, 3), &[Token::Str("8.3")]);   // frozen
serde_json::from_str::<PhpVersion>("8.3").is_err();            // number → error
serde_json::from_str::<PhpVersion>("8").is_err();              // int → error
```

::: tip
The string representation is what makes the type safe to embed in TOML config
and JSON IPC payloads alike - a bare `8.3` in TOML would be a float and lose the
distinction between `8.10` and `8.1`.
:::

## `Site` and `SiteKind`

A `Site` is a routable target with a validated name, a document root, a served
web subpath, a PHP version, an HTTPS flag, and a kind. Fields are **private** to
enforce the name invariant; the type exposes accessors and typed setters.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteKind {
    Parked,   // auto-discovered under a parked directory
    Linked,   // explicitly registered
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    name: String,
    document_root: PathBuf,
    web_subpath: PathBuf,   // served web root, relative to document_root ("" = root)
    php: PhpVersion,
    secure: bool,
    kind: SiteKind,
}
```

Construction goes through `Site::parked` or `Site::linked`, both of which
validate and lowercase the name and **initialise `secure = false`** (promote
with `set_secure`):

```rust
pub fn parked(name: &str, document_root: impl Into<PathBuf>, php: PhpVersion)
    -> Result<Self, CoreError>;
pub fn linked(name: &str, document_root: impl Into<PathBuf>, php: PhpVersion)
    -> Result<Self, CoreError>;
```

Accessors: `name() -> &str`, `document_root() -> &Path`,
`web_subpath() -> &Path`, `php() -> PhpVersion`, `secure() -> bool`,
`kind() -> SiteKind`. Setters: `set_document_root`, `set_web_subpath`,
`set_php`, `set_secure`, `set_kind`.

`served_root() -> PathBuf` is the directory the proxy actually serves:
`document_root` when `web_subpath` is empty (avoiding a stray `join("")`
trailing separator), else `document_root.join(web_subpath)`. It is **defensive by
construction - it can never escape the document root**: an absolute or
`..`-bearing `web_subpath` (which `Path::join` would let climb out) falls back to
serving the document root. The authoritative containment check is in `yerd-config`
at load time; `served_root` is the second line of defence because `Site` itself
does no path validation.

There is **no `set_name`**. The name is immutable after construction because it
doubles as the router's lookup key - renaming is a router-level remove/reinsert
operation, not a field mutation. This is what makes `SiteRouter::get_mut` safe:
a caller can mutate any field of a stored site without the routing key drifting.

### Name validation

`validate_and_lowercase_name` runs a pinned, ordered algorithm. The order is
load-bearing and is pinned by tests - e.g. `ContainsDot` (step 2) beats
`LabelTooLong` (step 6), and `LeadingOrTrailingHyphen` (step 5) beats length:

1. empty → `Empty`
2. contains `.` → `ContainsDot` (sites are single DNS labels)
3. byte outside `[A-Za-z0-9-]` (including any non-ASCII or whitespace) →
   `InvalidCharacter`
4. lowercase
5. leading/trailing `-` → `LeadingOrTrailingHyphen`
6. length > 63 bytes → `LabelTooLong` (RFC 1035 single label; byte length equals
   char length because step 3 rejected non-ASCII)

### Document root is *not* validated

```rust
// document_root is **not** validated by yerd-core - this is a pure crate.
```

`document_root` may be empty, relative, or non-canonical. Path semantics,
existence, and platform normalisation belong to `yerd-config` (load time) and
[`yerd-platform`](./yerd-platform) (runtime). Serde uses `PathBuf`'s default
string representation, which is lossy for paths that are not valid UTF-8;
callers needing a guaranteed-UTF-8 path must normalise upstream.

### Serde shape

`Site` has a hand-written `Serialize` and a `Deserialize` that routes through a
private `Wire` struct with `#[serde(deny_unknown_fields)]` and then re-runs name
validation/lowercasing. `web_subpath` is **skipped when empty** (the struct
serialises 5 fields then, 6 when a subpath is set), so the byte shape for a
root-served site is byte-identical to before the field existed:

```json
{"name":"foo","document_root":"/srv/foo","php":"8.3","secure":false,"kind":"parked"}
{"name":"app","document_root":"/srv/app","web_subpath":"public","php":"8.3","secure":false,"kind":"linked"}
```

The `Wire` deserialiser marks `web_subpath` `#[serde(default)]`, so a payload
written before the field existed (no `web_subpath` key) parses as the empty
subpath. Deserialisation lowercases the name, rejects invalid names, and rejects
*other* unknown fields - so config files and IPC payloads can't smuggle an
unvalidated site past the type boundary.

## `Tld`

A validated, lowercased, ASCII-only DNS-suffix newtype used by the router for
TLD enforcement.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tld(String);

impl Tld {
    pub fn new(s: &str) -> Result<Self, CoreError>;   // validate + lowercase
    #[must_use] pub fn as_str(&self) -> &str;
}

impl Default for Tld {                 // yields the canonical ".test"
    fn default() -> Self { Self(String::from("test")) }
}
```

`Default` returns the canonical `test` TLD - the *only* hard-coded TLD
construction in the crate, and a test (`default_is_test_and_matches_new`) walks
every validation step against `"test"` so a future tightening of `validate`
can't silently break the default.

Validation (`Tld::new` / `FromStr` / `Deserialize`) is again a pinned algorithm:
reject empty; strip one trailing `.` then reject leading/trailing/empty dots;
cap total length at 253 bytes; reject non-ASCII and whitespace; lowercase; then
per-label checks (no empty labels → `ConsecutiveDots`, ≤ 63 bytes, `[a-z0-9-]`
only, no leading/trailing hyphen). Multi-label suffixes such as `"dev.local"`
are valid. Serde shape is a plain string (`"test"`).

## `php_settings`

A pure module modelling the small, fixed set of global PHP ini directives Yerd
manages. These values flow **unescaped** into every installed version's FPM pool
config as `php_value[...]` / `php_flag[...]` lines, so `validate_value` is the
**security boundary** against config injection. It runs when a value is set
(CLI + daemon), when config is loaded (`yerd-config`), and defensively again at
render time ([`yerd-php`](./yerd-php)).

The allowlist (extend here to support more directives):

| Directive             | Kind                          | Renders as  |
| --------------------- | ----------------------------- | ----------- |
| `memory_limit`        | byte size (`-1` allowed)      | `php_value` |
| `max_execution_time`  | non-negative integer          | `php_value` |
| `max_input_time`      | non-negative integer          | `php_value` |
| `max_file_uploads`    | non-negative integer          | `php_value` |
| `upload_max_filesize` | byte size                     | `php_value` |
| `post_max_size`       | byte size                     | `php_value` |
| `display_errors`      | flag (boolean)                | `php_flag`  |
| `error_reporting`     | int or constant expression    | `php_value` |
| `ffi.enable`          | admin switch (on/off, unseeded) | `php_admin_value` (`true` when on, omitted when off or for legacy versions) |

Public surface:

```rust
pub fn is_supported(name: &str) -> bool;
pub fn supported_names() -> Vec<&'static str>;       // declaration order
pub fn directive(name: &str) -> Option<&'static str>; // "php_flag" | "php_admin_value" | "php_value"
pub fn validate_value(name: &str, value: &str) -> Result<(), PhpSettingError>;
pub fn canonical_value(name: &str, value: &str) -> String;
pub fn fpm_value(name: &str, value: &str) -> Option<String>; // None = emit no line
pub fn applies_to_version(name: &str, version: PhpVersion) -> bool;
```

`validate_value` enforces a global invariant *before* the per-kind shape:
non-empty / not all-whitespace, `≤ 256` bytes, no control characters, and none
of the FPM/ini metacharacters `[ ] = ; #`. The per-kind validators are
hand-rolled (no `regex` dependency): byte sizes accept `\d+[KMGkmg]?` (plus `-1`
only when `allow_unlimited`), integers accept ASCII digits, flags accept
`on|off|1|0|true|false` case-insensitively, and `error_reporting` accepts an
integer or a constant expression limited to `[A-Za-z0-9_ &|~^()-]`.
`canonical_value` normalises validated booleans to `On`/`Off` and trims the
rest.

::: warning Security boundary
Injection attempts - embedded newlines, `;`, `#`, `]`, `=`, or over-length
input - are all rejected here. Downstream renderers re-validate, but this is the
first and primary gate.
:::

## `php_pool` - FPM pool-block settings

FPM's pool knobs (`pm`, `pm.max_children`, …) are **not** ini directives: they
sit in the pool block of the generated config, not behind `php_value[…]`.
Setting one through the free-form directives path would render
`php_value[pm.max_children]`, which FPM refuses with `ERROR: Unable to set
php_value` on every worker spawn - so `php_directives::reserved` denies the whole
`pm.` prefix and points here.

```rust
pub const DEFAULT_MAX_CHILDREN: u32 = 16;

pub fn validate_name(name: &str) -> Result<(), PoolSettingError>;   // allowlist of one
pub fn validate_value(value: &str) -> Result<u32, PoolSettingError>; // 1..=1024
pub fn override_max_children(settings: Option<&BTreeMap<String, String>>) -> Option<u32>;
```

Yerd exposes exactly one knob, `max_children`, so `validate_name` is an
allowlist of one rather than a shape check - pool settings are a typed surface,
not free-form ini. `validate_value` accepts a plain run of ASCII digits
(surrounding whitespace trimmed) inside `1..=1024`; a leading sign or a decimal
point is rejected rather than coerced.

`DEFAULT_MAX_CHILDREN` is the single source of truth for the default:
[`yerd-php`](./yerd-php)'s `PoolConfig::dev_defaults` renders it and the CLI
prints it as `(default)`, so the two cannot drift. `override_max_children`
returns `None` both when a version has no override *and* when its stored value
no longer validates, which is what makes a bad hand-edit of `[php.pool]` degrade
to the default instead of breaking the pool.

## `route_rule` - path prefix to a local file {#route-rule}

A `RouteRule` maps a URI path prefix to a target **under the site's served
root**: `api/index.php` for a nested front controller, `index.html` for SPA
history-API routing. It is the local-file sibling of `ProxyRule`, which forwards
to an HTTP upstream instead.

```rust
pub struct RouteRule { /* private: prefix + target */ }

impl RouteRule {
    pub fn new(prefix: &str, target: &str) -> Result<Self, CoreError>;
    #[must_use] pub fn prefix(&self) -> &str;
    #[must_use] pub fn target(&self) -> &str;
    #[must_use] pub fn matches_path(&self, path: &str) -> bool;
}
```

`new` validates the prefix as absolute, free of control characters, spaces, `?`
and `#` (none of which can appear in a `uri.path()`) and of any `..` component,
then normalises a trailing slash away (`/api/` → `/api`; root stays `/`). The
target is validated as a **safe relative path** - non-empty, no control
characters, and no root, drive prefix, or `..` component - so it can only ever
resolve to a descendant of the served root. Containment is re-checked against
the real filesystem at request time; this is the first line of defence, not the
only one.

Matching is boundary-correct (`/api` matches `/api` and `/api/user` but never
`/apix`), and longest-prefix-wins is applied by the caller -
[`yerd-proxy`](./yerd-proxy)'s `pure::route_rules::match_route`, the mirror of
this crate's `match_rule` for proxy rules.

::: info Why the prefix checks are duplicated
`RouteRule::new` deliberately repeats `ProxyRule::new`'s prefix validation
rather than sharing a helper: both are shipped types, and a shared helper would
mean either one's rules could not move without the other's. Each keeps its own
table tests, which is what catches drift.
:::

## `response_header` - per-site custom response headers {#response-header}

A `ResponseHeader` is a name and value the proxy sets on every response for a
PHP site or whole-host proxy, replacing any same-named header. Like `RouteRule` it carries no serde
impls; `yerd-config` and `yerd-ipc` own the wire structs.

```rust
pub struct ResponseHeader { /* private: name + value */ }

impl ResponseHeader {
    pub fn new(name: &str, value: &str) -> Result<Self, CoreError>;
    #[must_use] pub fn name(&self) -> &str;
    #[must_use] pub fn value(&self) -> &str;
    #[must_use] pub fn has_name(&self, other: &str) -> bool;
}
```

`new` requires the name to be a non-empty RFC 9110 token and refuses the
headers Yerd manages itself (`Connection`, `Keep-Alive`, `Transfer-Encoding`,
`Upgrade`, `TE`, `Trailer`, `Content-Length`, `Host`, and any `Proxy-*`) plus
those whose replacement breaks the response (`Set-Cookie`, `Content-Encoding`,
`Content-Range`, `Location`), compared ignoring case. The value is trimmed of surrounding spaces and tabs,
must be non-empty, and may hold no control character other than a tab: exactly
the set `http::HeaderValue` accepts, so a validated header always converts in
the proxy. The name keeps the user's casing for display; `has_name` is the
case-insensitive comparison the daemon and config use for "the same header".
Validation is hand-rolled over bytes so this crate needs no `http` dependency.

`SiteRouter` stores the lists per site or whole-host proxy name (the two
namespaces are disjoint; `response_headers_for` / `set_response_headers`, and
`remove_proxy` clears a proxy's list), like routing rules, but behind an `Arc` so the proxy
takes a per-request handle with `shared_response_headers` instead of copying.

## `service_directives` - free-form service config overrides {#service-directives}

Yerd regenerates a config-backed service's own config file on every start, so a
hand edit there is clobbered. Instead, overrides are rendered into a sidecar
(`conf.d/10-yerd.<ext>`) that the generated config includes *after* its own
settings. Those overrides are not typed - Yerd cannot know every directive of
every engine - so what this module guarantees is narrower and more important:
**an override can never corrupt a generated config file**.

```rust
pub enum OverrideDialect { MyCnf, PostgresConf, RedisConf, ClickHouseXml, ElasticsearchYml }

pub fn dialect_for(type_id: &str) -> Option<OverrideDialect>;   // None = accepts no overrides
pub const fn file_ext(dialect: OverrideDialect) -> &'static str;
pub const fn inlines_sidecars(dialect: OverrideDialect) -> bool;
pub fn yaml_quote(value: &str) -> String;
pub fn reserved(dialect: OverrideDialect, name: &str) -> Option<&'static str>;  // hint if denied
pub fn validate_name(name: &str) -> Result<(), OverrideError>;
pub fn validate_value(dialect: OverrideDialect, value: &str) -> Result<(), OverrideError>;
pub fn render_managed(dialect: OverrideDialect, overrides: &BTreeMap<String, String>) -> String;
pub fn render_local_stub(dialect: OverrideDialect) -> String;
pub fn scan_local(dialect: OverrideDialect, content: &str) -> Vec<LocalOverrideIssue>;
```

`OverrideDialect` is the **whole capability descriptor**: the line form, the
sidecar file extension, and the engine's native include directive (rendered by
[`yerd-services`](./yerd-services)'s `config_render::render_include_lines`) are
all total functions of it, so they cannot disagree. `dialect_for` is therefore
the single source of truth for "does this service accept overrides at all" - it
backs `Service::override_capability`, the CLI's client-side check, and
`yerd-ipc`'s `ServiceStatus::supports_overrides`. Meilisearch, MongoDB, versitygw
and Reverb are argv/env driven and map to `None`.

`ClickHouseXml` (`clickhouse`, extension `xml`) renders each override as one
XML-escaped `<name>value</name>` element inside a `<clickhouse>` root, so its
quote characters stay inert and are accepted. Because the elements are
top-level, `reserved` refuses every dotted name: one whose first segment is
reserved (such as `logger.level`) gets that entry's hint, any other a hint
pointing nested settings, and query settings under `<profiles><default>`, at
`50-local.xml`. Its local stub is an XML comment plus an empty `<clickhouse>`
root, since ClickHouse refuses to start on an empty or rootless file in
`conf.d`.

`ElasticsearchYml` (`elasticsearch`, extension `yml`) renders each override as
one flat `name: "value"` line, with `yaml_quote` escaping `\` and `"`, so quote
characters are accepted. Elasticsearch has no include directive, so
`inlines_sidecars` is true for it alone: [`yerd-services`](./yerd-services)
copies both sidecars into the generated `elasticsearch.yml` rather than
including them. `reserved` covers every key Yerd writes there, because
Elasticsearch refuses a duplicate key, plus every setting under the
`xpack.security.` prefix. Its local stub is all comments.

Validation is the **injection boundary**, and it runs four times: when an
override is set (CLI and daemon), when the config is loaded from disk
(`yerd-config`, leniently - a bad entry is dropped rather than failing the
load), and defensively again at render time. Names are ≤ 128 bytes and start
with a letter or `_`; values are ≤ 512 bytes (twice `php_directives`' cap, since
a real `sql_mode` list runs long) with no control characters, `;`, or `#`, and -
outside PostgreSQL, whose values are quoted - no quote characters either, since
an unbalanced quote aborts the whole config load.

`reserved` is the per-dialect denylist for directives Yerd manages through typed
paths (the port, data directory, socket, pid file, logging, the MySQL/MariaDB
bootstrap `init-file`, the loopback binding, and the engines' own `include`
directives). It returns the *hint* naming the right command, not just a bool.
Matching folds case in every dialect and additionally folds `-`/`_` for the
MySQL family, so `Bind_Address` is refused just as `bind-address` is.

`scan_local` is the read-only counterpart: it parses the hand-edit file
(`conf.d/50-local.<ext>`, which Yerd creates once via `render_local_stub` and
never rewrites) and returns one `LocalOverrideIssue` per line that names a
reserved directive or parses as no directive at all. For `ClickHouseXml` it
runs a minimal tag scan instead (comments and `<?...?>` / `<!...>` markup
skipped, no CDATA handling): a reserved element opened as a direct child of the
root is flagged at its line, and nesting that doesn't balance is reported once
as malformed. For `ElasticsearchYml` it reads flat `key: value` lines only:
indented lines, list items, document markers and valueless `key:` block
openers are skipped, so nested YAML is not checked. [`yerd-doctor`](./yerd-doctor)
turns each into a `ServiceOverrideInvalid` warning; the remedy is the user's own
editor, since rewriting the file would undo their work.

## `network` - outbound proxy model {#network}

Every outbound-proxy decision, with no I/O:

- `OutboundProxyMode` (`system` / `manual` / `off`) and `ProxySource` (which
  source won), both serialised `snake_case` and pinned in `wire_stability.rs`.
- `ProxyUrl::parse` validates `http[s]://[user[:password]@]host[:port]` (scheme
  defaults to `http`; SOCKS, paths and queries are rejected). Its `Debug` prints
  `redacted()`, so a derived `Debug` on a containing struct never leaks a
  password. Parse errors are `CoreError::InvalidProxyUrl { reason }` with no
  input.
- `normalize_bypass_entry` / `bypass_list` build the bypass list:
  `MANDATORY_BYPASS` (`localhost`, `127.0.0.1`, `127.0.0.0/8`, `::1`), then
  `.<tld>`, then user and source entries, normalised by
  `normalize_bypass_entries` (`*.x` becomes `.x`; plain hosts, leading-dot
  entries, IPs and CIDRs are kept; duplicates dropped in order).
- `from_env_lookup` reads `*_proxy` variables through an injected lookup;
  `resolve` takes the manual URLs (HTTPS falls back to HTTP) or the first
  non-empty reading among env, OS and login shell.
- `scrub` and `merge_submitted` keep passwords out of messages and stop a
  redacted `***` from ever being stored.
- `child_env_plan`, `render_env_file`, `parse_env_file` and `shim_fill_in`
  define the child-process environment, the `network.env` format, and the rule
  that a shim adds nothing when the caller already names a proxy
  (`http_proxy`, `https_proxy`, `all_proxy`, either case), and merges a
  caller-only `no_proxy` with Yerd's bypass list.

## `detect`

A pure module that decides which subdirectory of a PHP project is its web root.
It is the *decision* half of framework detection; the *I/O* half - reading
`composer.json` and stat-ing marker files - lives in
[`yerd-platform`](./yerd-platform), which feeds this function a `ProjectSignals`.

```rust
pub struct ProjectSignals {
    pub composer_requires: BTreeSet<String>,   // lowercased composer package names
    pub markers: BTreeSet<String>,             // present root markers: "artisan", "wp-config.php", …
    pub web_dirs_with_index: BTreeSet<String>, // candidate dirs containing index.php
}

pub struct Detection { pub subpath: PathBuf, pub resolved: bool } // "" = serve root

pub fn detect(sig: &ProjectSignals) -> Detection;

pub const WEB_DIR_CANDIDATES: &[&str]; // ["public", "web", "webroot", "pub"]
pub const ROOT_MARKERS: &[&str];       // the marker files/dirs the gatherer probes
```

`detect` runs a first-match-wins precedence: Laravel / Symfony (4+) /
CodeIgniter 4 → `public`, CakePHP → `webroot`, Drupal (Composer) / Yii2 → `web`,
Magento 2 → `pub`, WordPress / plain-PHP → root, then a generic
"first candidate web dir with an `index.php`" fallback, then root.

`Detection::resolved` is the signal the daemon's filesystem watcher keys on: it
is `true` for every confident branch (a framework or web dir was identified, or
the project is a confident root like WordPress) and **`false` only for the
no-evidence fallback** - an empty folder served at root provisionally. The daemon
keeps watching the unresolved ones so a project cloned in later is picked up. The
shared `WEB_DIR_CANDIDATES` / `ROOT_MARKERS` consts keep the pure decider and the
platform gatherer from drifting on what to probe. Every branch is table-tested
with fixture `ProjectSignals` (precedence, mixed signals, empty-project default).

## `Domain` and the effective-set algebra

A `Domain` is the **sub-part** of a routable host - everything left of the
configured TLD. For TLD `test`: `foo`, `api.foo`, `*.foo`, `*.api.foo`. Storing
the sub-part (not the FQDN) is canonical because the router strips the TLD before
matching, and it keeps the value TLD-agnostic. A leftmost `*` label is a
**single-label wildcard**. `Domain` deliberately derives no serde - config
persists it through wire mirrors, and IPC carries FQDN strings.

```rust
pub struct Domain { /* private: the validated sub-part */ }

impl Domain {
    #[must_use] pub fn apex(name: &str) -> Self;                 // a site's default exact domain
    pub fn parse(fqdn: &str, tld: &str) -> Result<Self, CoreError>;   // strips + checks the TLD
    pub fn parse_subpart(sub: &str) -> Result<Self, CoreError>;       // from stored config
    #[must_use] pub fn as_str(&self) -> &str;                    // the stored sub-part
    #[must_use] pub fn is_wildcard(&self) -> bool;              // leftmost label is '*'
    #[must_use] pub fn to_fqdn(&self, tld: &str) -> String;    // sub-part + '.' + tld
}
```

Two free functions own the pure "effective set" algebra a site's routable domains
are computed with (`implicit_default ± delta`):

- `effective_domains(name, added, suppressed) -> Vec<Domain>` = `({apex} - suppressed) + added`, de-duplicated, apex-first. There is **no** implicit subdomain catch-all; the default set is just the apex. Zero-exact normalization restores the apex if a hand-edited config would otherwise leave only wildcards, so a site is always reachable under one concrete host.
- `choose_primary(name, effective, stored) -> Domain` picks the canonical, displayed domain: the stored primary if it is exact and still present, else the apex if present, else the first exact. A wildcard is never a primary.

`DomainErrorReason` (on `CoreError::InvalidDomain`) enumerates the shape failures
(`Empty`, `EmptyLabel`, `MisplacedWildcard`, `BareWildcard`, `NotUnderTld`,
`TooLong`, `LabelTooLong`, `InvalidCharacter`, `LeadingOrTrailingHyphen`).

## `SiteRouter` and `RouterConfig`

`RouterConfig` pairs a `Tld` with a **cached** `".{tld}"` suffix used on the hot
path. Its invariant - `dotted_tld == format!(".{}", tld.as_str())` - is upheld
by construction only; there is no field-by-field constructor.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterConfig {
    tld: Tld,
    dotted_tld: String,   // cache; NEVER serialised
}

impl RouterConfig {
    pub fn new(tld: &str) -> Result<Self, CoreError>;   // validates
    #[must_use] pub fn with_tld(tld: Tld) -> Self;      // pre-computes dotted_tld
    #[must_use] pub fn tld(&self) -> &str;
    #[must_use] pub fn tld_typed(&self) -> &Tld;
}
```

Serde emits exactly one field, `tld` (`{"tld":"test"}`); the `dotted_tld` cache
is never serialised, and `Deserialize` rebuilds it via `RouterConfig::new` with
`deny_unknown_fields`.

`SiteRouter` keeps a `BTreeMap<String, Site>` keyed by `site.name()` (for
identity and ordered iteration), plus - since the multi-domain feature - two
`HashMap` routing indices built from every site's effective domain set: `exact`
(sub-part → name) and `wildcards` (`*.rest` → name), and per-site `domains` /
`primaries` maps. `Default` is **deliberately not derived** - callers must pass a
config consciously rather than relying on an implicit `"test"`.

```rust
impl SiteRouter {
    #[must_use] pub fn new(config: RouterConfig) -> Self;
    pub fn from_sites(config: RouterConfig, sites: impl IntoIterator<Item = Site>)
        -> Result<Self, CoreError>;                       // first dup aborts
    pub fn insert(&mut self, site: Site) -> Result<(), CoreError>;   // DuplicateSite
    // Insert a site with an explicit effective domain set + chosen primary; the
    // colliding-key safety net returns DuplicateSite / DuplicateDomain.
    pub fn insert_with_domains(&mut self, site: Site, effective: Vec<Domain>, primary: Domain)
        -> Result<(), CoreError>;
    pub fn remove(&mut self, name: &str) -> Result<Site, CoreError>; // SiteNotFound
    #[must_use] pub fn get(&self, name: &str) -> Option<&Site>;
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Site>;
    pub fn iter(&self) -> impl Iterator<Item = &Site> + '_;          // name order
    #[must_use] pub fn len(&self) -> usize;
    #[must_use] pub fn is_empty(&self) -> bool;
    #[must_use] pub fn config(&self) -> &RouterConfig;
    #[must_use] pub fn resolve(&self, host: &str) -> Option<&Site>;
    // Domain accessors used by the daemon's DTO/doctor surfaces:
    #[must_use] pub fn domain_owner(&self, domain: &Domain) -> Option<&str>;
    #[must_use] pub fn primary_domain(&self, name: &str) -> Option<&Domain>;
    #[must_use] pub fn effective_domains(&self, name: &str) -> Option<&[Domain]>;
    #[must_use] pub fn apex_shadowed_by(&self, name: &str) -> Option<&str>;
}
```

Because the map is a `BTreeMap`, `iter` yields sites in lexicographic name order
deterministically. `get_mut` is invariant-safe precisely because `Site` has no
`set_name`. The plain `insert` gives a site only its default apex;
`insert_with_domains` is how the daemon installs a customised domain set.

### The `resolve` algorithm

`resolve` maps a raw `Host:` header value to at most one site. It first
normalises the host (via the private `host` module), then does an exact lookup
followed by a **single-label wildcard** lookup. There is **no** implicit
subdomain catch-all: an uncustomised site answers only its exact apex.

**Step 1 - host normalisation** (`host::normalise`), returning either a clean
hostname or `Unroutable`:

```
1. empty                              → Unroutable
2. starts with '['  (IPv6/bracketed)  → Unroutable
3. any non-ASCII byte                 → Unroutable
4. strip port via rsplit_once(':'):
     - no ':'                         → keep
     - tail empty or all-digits       → strip it
     - otherwise (junk tail)          → Unroutable
5. empty after strip                  → Unroutable
6. strip one trailing '.'  (FQDN)     → if now empty, Unroutable
7. starts with '.'                    → Unroutable
8. lowercase if any uppercase; else borrow (Cow)
```

The `Cow` return means the common already-normalised case (`"foo.test"`)
allocates nothing.

**Step 2 - routing**, on the normalised hostname:

```
let sub = host.strip_suffix(".{tld}")?;     // must end with the TLD; None otherwise
if host == tld          → None              // bare TLD has no site label
if sub.is_empty()       → None
if exact.get(sub)       → Some              // exact match beats wildcard
// single-label wildcard: replace the LEFTMOST label with '*', one lookup only
if let Some((_, rest)) = sub.split_once('.') {
    if wildcards.get(&format!("*.{rest}"))  → Some
}
None
```

Exact is always tried before the one wildcard candidate, so exact beats wildcard.
A wildcard matches exactly one label: `*.foo` (stored for a site) answers
`api.foo.test` but never `x.api.foo.test` (which needs `*.api.foo`). With only
`foo` registered, `api.foo.test` is unresolved (404). This lets `foo.test` and
`*.foo.test` belong to two **different** sites.

The behaviour is pinned by the router's table tests. Representative rows (site
`foo` registered with default apex only, unless a domain is noted):

| Host                | Resolves to | Rule                                      |
| ------------------- | ----------- | ----------------------------------------- |
| `foo.test`          | `foo`       | exact apex                                |
| `foo.test:8443`     | `foo`       | port stripped                             |
| `foo.test:abc`      | -           | port junk → unroutable                    |
| `[::1]:8080`        | -           | IPv6 literal                              |
| `foo.test.`         | `foo`       | trailing FQDN dot stripped                |
| `FOO.TEST`          | `foo`       | case-insensitive                          |
| `föö.test`          | -           | non-ASCII                                 |
| `foo.example`       | -           | wrong TLD                                 |
| `test`              | -           | bare TLD                                  |
| `api.foo.test`      | -           | no implicit catch-all (apex-only default) |
| `api.foo.test`      | `foo`       | when `*.foo` is registered on `foo`       |
| `x.api.foo.test`    | -           | single-label wildcard doesn't nest        |
| `foo..test`         | -           | embedded empty label                      |
| `foo.dev.local`     | `foo`       | multi-label custom TLD                    |

::: info
`resolve` returns `&Site`, so a hit gives the caller the full record -
document root, served web root (`served_root()`), PHP version, and `secure` flag -
needed to dispatch the request. The proxy and daemon hold a `SiteRouter` and call
`resolve` per request.
:::

## Error model

`CoreError` is the single error type for every fallible public API in the crate.
Each variant carries a typed `*Reason` sub-enum so callers match on precise
failure modes without parsing message strings. Every error enum is
`#[non_exhaustive]`, so new variants are semver-compatible additions.

```rust
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CoreError {
    InvalidPhpVersion { input: String, reason: PhpVersionErrorReason },
    InvalidTld        { input: String, reason: TldErrorReason },
    InvalidDomain     { input: String, reason: DomainErrorReason },
    DuplicateSite     { name: String },
    DuplicateDomain   { domain: String },
    SiteNotFound      { name: String },
    InvalidSiteName   { name: String, reason: SiteNameErrorReason },
}
```

`DuplicateDomain` is the router's colliding-key safety net (mirroring
`DuplicateSite`), returned by `insert_with_domains` when two domains map to the
same routing key; the daemon feeds a pre-de-conflicted set so it never fires in
production.

`php_settings` has its own pair, `PhpSettingError` (`Unsupported` /
`InvalidValue`) with `ValueErrorReason`. All error types are `Send + Sync +
Clone + Eq`, which lets them cross the IPC boundary and be compared in tests.

## Tests and invariants

Each module carries exhaustive unit tests (reason-by-reason validation tables,
ordering pins, serde-token assertions). Two **integration tests** under
`tests/` guard the cross-crate contract:

- **`serde_roundtrip.rs`** - proves the public types compose into the shapes
  downstream crates need. A `ConfigShape { php, tld, sites }` round-trips
  through TOML (mirroring what `yerd-config` loads), and an
  `IpcSetPhp { name, version }` round-trips through JSON (mirroring a `yerd-ipc`
  request payload). It asserts the human-readable forms, e.g.
  `php = "8.3"` and `tld = "test"` in TOML.

- **`wire_stability.rs`** - pins byte-exact JSON shapes for the public types.
  Renaming any public field, variant, or type name fails this file, which fails
  CI before [`yerd-ipc`](./yerd-ipc) can ship a divergent wire format:

  ```rust
  // PhpVersion          → "8.3"
  // SiteKind::Parked     → "parked"   (snake_case)
  // Site                 → {"name":"foo","document_root":"/srv/foo","php":"8.3","secure":false,"kind":"parked"}
  // RouterConfig::default → {"tld":"test"}
  ```

Together these make `yerd-core` the place where the wire contract is *defined
and frozen*, not merely consumed.

## Design boundaries - what `yerd-core` does *not* do

- **No I/O or async.** It never reads config, spawns FPM, or touches DNS - those
  live in `yerd-config`, [`yerd-php`](./yerd-php), [`yerd-dns`](./yerd-dns), and
  [`yerd-platform`](./yerd-platform).
- **No path validation.** `document_root` correctness is a load-time / runtime
  concern.
- **No `unsafe`.** Forbidden at the crate root and workspace-wide.
- **No implicit defaults that matter operationally.** `SiteRouter` has no
  `Default`; the only hard-coded value is the `.test` TLD via `Tld::default`.

## Source

Browse the crate on GitHub:
[`crates/yerd-core`](https://github.com/forjedio/yerd/tree/main/crates/yerd-core).

See also: [Crates Overview](../crates) · [IPC Protocol](../ipc-protocol) ·
[Architecture](../architecture) · [Cross-Platform Model](../cross-platform).
