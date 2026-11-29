# talaan-otel

OpenTelemetry (OTLP/HTTP) trace export for Talaan.

Part of [Talaan](https://github.com/talaan-dev/talaan), a lightweight LDAPv3 + SCIM directory server with a full
change history. A `tracing` layer that exports spans over OTLP/HTTP, configured by the standard `OTEL_*` environment variables.

```toml
[dependencies]
talaan-otel = { git = "https://github.com/talaan-dev/talaan-otel", tag = "v0.1.0" }
```

License: Apache-2.0
