# Host integration

QEMU exposes the guest virtio-serial port as a Unix-domain socket on the
host. The host is the socket client; the guest executor opens the
`/dev/vport*` character device.

Use a private directory for the socket and add these QEMU options:

```text
-chardev socket,id=agent_exec,path=/run/alpine.agent/exec.sock,server=on,wait=off
-device virtserialport,chardev=agent_exec,name=org.alpine.agent.exec.0
```

After QEMU creates the socket, the host connects to
`/run/alpine.agent/exec.sock` and exchanges newline-delimited JSON frames.
Keep the QEMU Guest Agent on its existing, separate port.

A host request is one JSON object followed by a newline. The host reads
newline-delimited event objects until it receives `command_finished`.
`output` events carry raw stdout/stderr bytes as base64. The host should
persist the exact request, every received event, and the final result in its
own run directory.

The executor processes one request at a time. A request ID names the
guest-side artifact set but is not an idempotency key. If the connection
drops before `command_finished`, the host cannot know from the transport
alone whether the command completed; record the result as indeterminate and
do not automatically replay non-idempotent commands.

If QEMU disconnects the host socket or hot-unplugs the virtio device, the
guest executor returns to port discovery. The host should reconnect when
QEMU's socket becomes available and wait for the next request/result exchange.
