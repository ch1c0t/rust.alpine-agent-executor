ROOT = File.expand_path("../..", __dir__)
BINARY = ENV.fetch(
  "ALPINE_AGENT_EXECUTOR",
  File.join(ROOT, "target", "debug", "alpine-agent-executor")
)

RSpec.configure do |config|
  config.before(:suite) do
    raise "executor executable is missing: #{BINARY}" unless
      File.file?(BINARY)
    raise "executor is not executable: #{BINARY}" unless
      File.executable?(BINARY)
  end
end
