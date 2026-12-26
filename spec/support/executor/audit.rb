module ExecutorAudit
  def audit_events
    return [] unless File.exist?(@audit)
    File.readlines(@audit).filter_map do |line|
      JSON.parse(line) if line.end_with?("\n")
    end
  end
end
