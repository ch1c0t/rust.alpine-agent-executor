module ExecutorPorts
  def plug_port(name: "org.alpine.agent.exec.0", entry: "vport0p1")
    master, slave = PTY.open
    slave.raw!
    FileUtils.mkdir_p(File.join(@sysfs, entry))
    File.write(File.join(@sysfs, entry, "name"), "#{name}\n")
    File.symlink(slave.path, File.join(@dev, entry))
    [master, slave, entry]
  end
  def unplug_port(master, slave, entry)
    FileUtils.rm_f(File.join(@sysfs, entry, "name"))
    FileUtils.rm_rf(File.join(@sysfs, entry))
    FileUtils.rm_f(File.join(@dev, entry))
    master.close unless master.closed?
    slave.close unless slave.closed?
  end
  def plug_ready_port(entry: "vport0p1")
    port = plug_port(entry: entry)
    expect { audit_events }.to eventually(
      record_event(
        "device_connected", details: {"class_entry" => entry}
      ), timeout: 3
    )
    port
  rescue StandardError
    unplug_port(*port) if port
    raise
  end
  def with_connected_port(entry: "vport0p1")
    port = plug_ready_port(entry: entry)
    yield port.first
  ensure
    unplug_port(*port) if port
  end
end
