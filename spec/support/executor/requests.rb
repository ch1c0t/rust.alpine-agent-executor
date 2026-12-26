module ExecutorRequests
  def send_request(master, request)
    master.write(JSON.generate(request) + "\n")
  end

  def read_event(master, timeout: 4)
    Timeout.timeout(timeout) do
      loop do
        line = master.gets
        raise "virtio stream closed" unless line
        return JSON.parse(line)
      end
    end
  end

  def run_request(master, id:, executable:, args: [], timeout_ms: 3000)
    send_request(master, {
      protocol: 1, request_id: id, executable: executable,
      args: args, timeout_ms: timeout_ms
    })
    events = []
    loop do
      event = read_event(master)
      events << event
      break if event["type"] == "command_finished"
    end
    events
  end
end
