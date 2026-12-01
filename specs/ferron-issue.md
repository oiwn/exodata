# Ferron Connection Exhaustion

Incident record, root cause, and remediation plan for Ferron (the TLS proxy in front of the app, see [infrastructure.md](infrastructure.md)) running out of file descriptors.

## Incident (2026-12-01)

- Symptom: Cloudflare returned 522/502 for `exodata.space` and `mcp.exodata.space`. At the origin, even Ferron-only responses (the port-80 redirect, static `/data`) took 15–30 s or timed out. The app on `127.0.0.1:3000` answered in under 10 ms. Host load was ~0.
- Ferron log: `Cannot accept a connection: Too many open files (os error 24)`, about 17.8k lines from 12:23 UTC. An earlier 4-minute burst occurred on 2026-11-20 at 20:30 UTC.
- State at failure: Ferron fd count 1024/1024 (systemd default soft `LimitNOFILE`), about 1010 `ESTABLISHED` sockets on :443, all from Cloudflare ranges.
- Socket idle time (`ss -ti`, `lastrcv`): median about 12 days, max about 20.7 days, which is roughly the process uptime since 2026-11-10. No socket had a keepalive timer (`ss -o`).
- Trigger: traffic rose from ~900 to 3000–3700 requests/hour starting 2026-12-01 12:00 UTC.
- Recovery: `systemctl restart ferron`.

## Root Cause

1. **Normal pool.** Cloudflare keeps a pool of origin connections whose size scales with traffic. After the restart the pool settled at about 565 connections at ~100 req/min, all idle under 15 min. Cloudflare closes origin connections after 900 s idle.
2. **Stale sockets accumulate.** Connections whose peer disappeared without a FIN/RST reaching the origin stay `ESTABLISHED` forever:
   - Ferron 2.x sets no client-side idle timeout. In `ferron/src/handler.rs`, the hyper `http2::Builder` is configured only with `h2_*` sizes, with no `keep_alive_interval`.
   - Ferron does not enable `SO_KEEPALIVE` on listener or accepted sockets (`ferron/src/listeners/tcp.rs`).
   - The `timeout` directive (default 300000 ms) covers request processing only, not idle connections.
3. **Failure.** The normal pool plus weeks of stale sockets plus a traffic spike exceeded 1024 fds, and new connections could not be accepted.

Verified in source tags `2.7.0` (deployed from the nixpkgs pin) and `2.8.1` (current nixpkgs): neither has client keepalive or an idle timeout.

## Upstream

- [ferronweb/ferron#1022](https://github.com/ferronweb/ferron/issues/1022) (open): "HTTP/2 idle connections are never closed". It was filed against `3.0.0-rc.11` and finds the root cause in the `zincio-http` default of `idle_timeout: None`. It does not mention 2.x.
- Planned: a comment on #1022 with the 2.7.0 production data above (draft prepared, not yet posted), and optionally a small 2.x PR with patch A + B below.

## Remediation

| Step | Change | Status |
|---|---|---|
| 1 | `LimitNOFILE = 65536` in `infrastructure/nix/modules/ferron.nix` `serviceConfig` | planned |
| 2 | Alert in Grafana on `os error 24` in the `ferron.service` journal, or on :443 established count above a threshold | planned |
| 3A | Patch: TCP keepalive on the listener socket via `socket2::TcpKeepalive` (Linux accepted sockets inherit it), in `listeners/tcp.rs` | planned |
| 3B | Patch: hyper `http2_builder.keep_alive_interval(..)` / `keep_alive_timeout(..)` in `handler.rs` (a timer is already set) | planned |
| 3C | A true configurable idle timeout (wrapping the IO; hyper h2 server has none). Left to upstream (#1022). | deferred |
| 4 | Bump Ferron 2.7.0 → 2.8.1 together with the patch | planned |

Patch delivery: `pkgs.ferron.overrideAttrs { patches = [ ./ferron-keepalive.patch ]; }`. No dependency changes (`socket2` is already a dependency), so `cargoHash` is unaffected. CI builds and pushes to Cachix; deploy with `just nix-deploy`.

## Verification

- Patch test: open a client connection, then silently drop its packets (`iptables -j DROP` on the client port). Unpatched: the server socket stays `ESTABLISHED` indefinitely. Patched: the socket is closed after the keepalive window (idle + probes × interval).
- Production: after the deploy, `ss -tni state established '( sport = :443 )'` shows no socket with `lastrcv` above ~15 min plus the keepalive window, and the Ferron fd count tracks traffic instead of uptime.
