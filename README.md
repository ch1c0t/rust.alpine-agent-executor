# rust.alpine-agent-executor

A Rust command executor for Alpine guests, controlled by a host over a
dedicated QEMU virtio-serial port. No guest network interface, IP address,
or SSH server is required.

The service discovers the port by its stable name under
`/sys/class/virtio-ports/*/name`; it does not assume a fixed
`/dev/vport*` number. It rescans while waiting, treats HUP/ERR/EOF as
disconnection, stops a running child when the transport disappears, and
reopens the port after it is hot-plugged again.

## Build

```sh
cargo build --release
cargo test
```

The release profile enables LTO, one codegen unit and stripping. The binary
is intended to be built for the guest architecture (for example, Alpine
Linux x86_64 or aarch64).

## QEMU configuration

Add a dedicated port alongside the existing QEMU Guest Agent port:

```sh
-chardev socket,id=agent_exec,path=/run/alpine.agent/exec.sock,server=on,wait=off
-device virtserialport,chardev=agent_exec,name=org.alpine.agent.exec.0
```

QEMU owns the host-side listening socket. The executor opens the guest-side
virtio character device. Keep QGA on its existing port. Put the socket in a
host directory accessible only to the `alpine.agent` process and QEMU.

## Run in the guest

```sh
alpine-agent-executor \
  --port-name org.alpine.agent.exec.0 \
  --audit-log /var/log/alpine-agent-executor/audit.jsonl \
  --runs-dir /var/lib/alpine-agent-executor/runs
```

Install the binary and, for OpenRC, install the supplied service files:

```sh
install -m 0755 target/release/alpine-agent-executor \
  /usr/sbin/alpine-agent-executor
install -m 0755 packaging/alpine-agent-executor.initd \
  /etc/init.d/alpine-agent-executor
install -m 0644 packaging/alpine-agent-executor.confd \
  /etc/conf.d/alpine-agent-executor
rc-update add alpine-agent-executor default
rc-service alpine-agent-executor start
```

The service starts before the device exists and waits for it to appear.
When unplugged, the active command is terminated and the executor returns to
discovery mode. It also handles the device node being assigned a different
`vport` number after reconnection.

## Security boundary

The virtio-serial port is a privileged host-to-guest control channel. Any
process able to write valid requests to the host side can ask the guest to
execute programs with the executor's UID. Restrict access to the QEMU socket
and run the executor under an identity with only the privileges needed by
the intended command set. Do not expose the port to untrusted guests or host
users.

The executor does not invoke a shell implicitly. It accepts an absolute
executable path and a separate argument vector. A request may still explicitly
launch a shell, so the host must treat the channel as trusted.

The guest audit log and run files are not tamper-proof against guest root.
The host should retain its own request/result journal, and may configure QEMU
to capture raw character-device traffic separately.

See [docs/PROTOCOL.md](docs/PROTOCOL.md) for the complete wire protocol and
audit artifacts.
