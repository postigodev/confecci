$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    if ((rustc -vV) -notcontains 'host: x86_64-pc-windows-msvc') { throw 'Use the Windows x64 MSVC toolchain' }
    cargo build --release --locked --bins
    if ($LASTEXITCODE) { throw 'Release build failed' }
    $stage = New-Item -ItemType Directory -Path ("target/package-" + [guid]::NewGuid())
    $null = New-Item -ItemType Directory -Force dist
    $null = New-Item -ItemType Directory -Path "$stage/assets","$stage/examples"
    Copy-Item target/release/confecci.exe,target/release/confecci-silent.exe,SETUP.md,LICENSE,THIRD_PARTY_NOTICES.txt -Destination $stage.FullName
    Copy-Item examples/procedural.toml -Destination "$stage/examples"
    $starter = (Get-Content examples/procedural.toml -Raw).Replace('../assets','./assets')
    [IO.File]::WriteAllText("$stage/confecci.toml",$starter)
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $name = 'confecci-v0.1.0-windows-x64.zip'
    $zip = Join-Path $stage.Parent.FullName ($stage.Name + '.zip')
    [IO.Compression.ZipFile]::CreateFromDirectory($stage.FullName,$zip)
    Copy-Item -LiteralPath $zip -Destination "dist/$name" -Force
    $hash = (Get-FileHash "dist/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $name" | Set-Content "dist/$name.sha256" -Encoding ascii
    Write-Output "$hash  $name"
} finally {
    Pop-Location
}
