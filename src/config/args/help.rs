const HELP: &str = concat!(
    "alpine-agent-executor [OPTIONS]\n",
    "\nRun JSONL requests over a named virtio-serial port.\n",
    "\n--port-name NAME          Port name\n",
    "--sysfs-root PATH         Virtio port sysfs root\n",
    "--dev-root PATH           Device node directory\n",
    "--audit-log PATH          Append-only JSONL audit log\n",
    "--runs-dir PATH           Per-request output directory\n",
    "--scan-interval-ms N      Hot-plug scan interval\n",
    "--max-frame-bytes N       Maximum request frame size\n",
    "-h, --help                Show this help\n",
    "--version                 Show version",
);

pub fn print() {
    println!("{HELP}");
}
