# Only run on a disposable GitHub-hosted runner. Never modify a developer's task.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Requires a GitHub-hosted Windows runner'
}
$app = (Resolve-Path target/release/confecci.exe).Path
$name = 'Confecci-Shuffle-' + [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
if (Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue) { throw 'Unexpected existing task' }
$config = Join-Path $env:RUNNER_TEMP 'schedule test.toml'
Copy-Item examples/procedural.toml $config
try {
    & $app schedule --config $config --interval-minutes 60
    if ($LASTEXITCODE) { throw 'Registration failed' }
    $task = Get-ScheduledTask -TaskName $name
    if ($task.Actions.Execute -ne (Join-Path (Split-Path $app) 'confecci-silent.exe') -or
        $task.Actions.Arguments -ne ('"' + $config + '"') -or
        $task.Settings.MultipleInstances -ne 'IgnoreNew' -or
        $task.Principal.LogonType -ne 'Interactive') { throw 'Unexpected task definition' }
    & $app schedule-status
    if ($LASTEXITCODE) { throw 'Status failed' }
} finally {
    & $app unschedule
    if ($LASTEXITCODE) { throw 'Removal failed' }
}
if (Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue) { throw 'Task remains' }
