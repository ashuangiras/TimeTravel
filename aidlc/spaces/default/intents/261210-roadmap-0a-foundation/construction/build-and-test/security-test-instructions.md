# Security test instructions: roadmap stage 0a

The one security-relevant change is a new third-party dependency, test-only.

| Check | Result |
|---|---|
| Scope of the dependency | `jsonschema =0.64.1` (default features off) is a dev-dependency of `timetravel-conformance` only; in no shipped tree (CLI 29 lines, bridge 38, viewer 498, all with 0 hits for `jsonschema` or `timetravel-conformance`); the contract's direct dependencies stay `serde` and `serde_json` |
| Network | default features are off because they add retrieval of remote schemas; the checks read only the local schema files and use no network after `cargo fetch --locked` |
| Licences | permissive (MIT, Apache-2.0, Zlib, Unicode-3.0, Unlicense, MIT-0) for the 39 third-party packages; no paid or closed-source tool (project rule) |
| Pin | exact (`=0.64.1`); a new release is a deliberate change that needs approval |
| Advisories | not scanned in this stage (no advisory scanner is part of the required toolchain); noted as not verified |
| Secrets | none added; no credential or environment variable is used |
