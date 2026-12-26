# Wire protocol

The executor waits for a named virtio-serial port and exchanges UTF-8 JSON
frames terminated by a single newline. One request is processed at a time.
The maximum request frame defaults to 1 MiB.

## Request

`protocol` must be `1`. Commands are invoked directly using
`execve` semantics; no shell is inserted by the executor.

```json
{
  "protocol": 1,
  "request_id": "bootstrap-000042",
  "executable": "/sbin/apk",
  "args": ["add", "curl"],
  "env": {"LANG": "C"},
  "cwd": "/",
  "timeout_ms": 30000
}
```

Only `protocol`, `request_id`, `executable`, `args`, `env`, `cwd`,
and `timeout_ms` are accepted. `cwd`, `env`, `args`, and
`timeout_ms` are optional. The executable must be an absolute path.
Requests are rejected when fields are invalid or unknown. Environment names must be valid ASCII identifiers. `PATH`, `IFS`, `ENV`, `BASH_ENV`, and every `LD_*` variable are reserved and rejected; the executor supplies a fixed `PATH`.

## Response events

Responses are JSONL objects with `protocol: 1` and a `type` field.

- `command_started`: process execution has begun.
- `output`: a stdout/stderr byte chunk, base64 encoded in `data_base64`.
- `command_finished`: exit code, PID, timing, manifest digest and
  stdout/stderr SHA-256 digests.
- `request_rejected`: invalid request; includes a reason.
- `protocol_error`: oversized frame or framing error.

A timeout kills the command process group and returns exit code 124 with
`timed_out: true`. Each command starts a new session so ordinary descendants
are included. On transport loss, the process group is killed and reaped;
the connection is abandoned without attempting to return a final frame.

## Audit artifacts

The configured audit JSONL contains acceptance, process start, timeout,
completion, device connection and disconnection events. Per-command files
are created under the configured runs directory:

- `request.json`: normalized request manifest; environment values are
  deliberately omitted to avoid recording secrets.
- `stdout.bin` and `stderr.bin`: exact process output bytes.
- `result.json`: exit status, timestamps and SHA-256 digests.

The executor records only environment variable names in the audit log.
The caller should maintain its own host-side journal and should retain the
raw virtio-serial traffic if independent host-side evidence is required.
