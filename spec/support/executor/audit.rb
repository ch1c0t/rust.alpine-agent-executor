module ExecutorAudit
  def audit_events
    return [] unless File.exist?(@audit)
    File.readlines(@audit).filter_map do |line|
      next unless line.end_with?("\n")
      JSON.parse(line) unless line.strip.empty?
    end
  end
end
