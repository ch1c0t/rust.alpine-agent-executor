module ExecutorAudit
  def audit_events
    return [] unless File.exist?(@audit)
    File.readlines(@audit).map { |line| JSON.parse(line) }
  end
end
