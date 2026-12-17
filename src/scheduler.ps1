$ErrorActionPreference = 'Stop'
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$name = "Confecci-Shuffle-$sid"
$service = New-Object -ComObject Schedule.Service
$service.Connect()
$folder = $service.GetFolder('\')
$task = $null
try { $task = $folder.GetTask($name) }
catch {
    if ($_.Exception.HResult -ne -2147024894 -and $_.Exception.InnerException.HResult -ne -2147024894) { throw }
}
$marker = 'Confecci periodic wallpaper shuffle'
if ($task -and $task.Definition.RegistrationInfo.Description -ne $marker) {
    throw "A different task already uses $name"
}
switch ($env:CONFECCI_OPERATION) {
    'status' {
        if (!$task) { Write-Output 'Not scheduled'; break }
        $definition = $task.Definition
        Write-Output "$name enabled=$($task.Enabled) interval=$($definition.Triggers.Item(1).Repetition.Interval) next=$($task.NextRunTime) lastResult=$($task.LastTaskResult)"
        Write-Output "$($definition.Actions.Item(1).Path) $($definition.Actions.Item(1).Arguments)"
    }
    'remove' {
        if ($task) { $folder.DeleteTask($name,0); Write-Output 'Schedule removed' }
        else { Write-Output 'Not scheduled' }
    }
    'register' {
        $minutes = [int]$env:CONFECCI_MINUTES
        $definition = $service.NewTask(0)
        $definition.RegistrationInfo.Description = $marker
        $definition.Principal.UserId = $sid
        $definition.Principal.LogonType = 3 # Interactive token
        $definition.Principal.RunLevel = 0 # Least privilege
        $definition.Settings.MultipleInstances = 2 # IgnoreNew
        $definition.Settings.DisallowStartIfOnBatteries = $false
        $definition.Settings.StopIfGoingOnBatteries = $false
        $definition.Settings.ExecutionTimeLimit = 'PT30M'
        $trigger = $definition.Triggers.Create(1)
        $trigger.StartBoundary = (Get-Date).AddMinutes($minutes).ToString('yyyy-MM-ddTHH:mm:ss')
        $trigger.Repetition.Interval = "PT$($minutes)M"
        $action = $definition.Actions.Create(0)
        $action.Path = $env:CONFECCI_EXE
        $action.Arguments = 'shuffle --config "' + $env:CONFECCI_CONFIG + '"'
        $null = $folder.RegisterTaskDefinition($name,$definition,6,$sid,$null,3)
        Write-Output "Scheduled $name every $minutes minutes"
    }
    default { throw 'Unknown scheduler operation' }
}
