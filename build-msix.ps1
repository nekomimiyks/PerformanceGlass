param(
    [string]$Executable = (Join-Path $PSScriptRoot 'PerformanceGlass.exe'),
    [string]$OutputDirectory = (Join-Path $PSScriptRoot 'dist'),
    [string]$PackageName = $env:STORE_PACKAGE_NAME,
    [string]$PackagePublisher = $env:STORE_PACKAGE_PUBLISHER
)
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($PackageName) -or [string]::IsNullOrWhiteSpace($PackagePublisher)) {
    throw 'Partner Centerの製品ID画面にあるPackage/Identity/NameとPublisherを指定してください。'
}
$Executable = (Resolve-Path -LiteralPath $Executable).Path
$version = (Get-Item -LiteralPath $Executable).VersionInfo.ProductVersion
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'EXEの製品バージョンを取得できません。' }
$makeAppx = $env:MAKEAPPX
if (-not $makeAppx) {
    $sdkRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    $sdk = Get-ChildItem -LiteralPath $sdkRoot -Directory | Sort-Object Name -Descending | Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'x64\makeappx.exe') } | Select-Object -First 1
    if ($sdk) { $makeAppx = Join-Path $sdk.FullName 'x64\makeappx.exe' }
}
if (-not $makeAppx) { throw 'Windows SDKのMakeAppx.exeが必要です。MAKEAPPXにも指定できます。' }
$makePri = Join-Path (Split-Path -Parent (Get-Command $makeAppx -CommandType Application).Source) 'makepri.exe'
if (-not (Test-Path -LiteralPath $makePri -PathType Leaf)) { throw 'MakeAppx.exeと同じ場所にWindows SDKのMakePri.exeが必要です。' }

# Reuse the exact PNG frames embedded by build.rs. Windows needs separate
# target-size candidates for both themes, even when the artwork is identical.
function Write-TaskbarIcons([string]$Directory) {
    $ico = [IO.File]::ReadAllBytes((Join-Path $PSScriptRoot 'assets\icon\performance-glass.ico'))
    $sizes = @(16,20,24,30,32,36,40,48,60,64,72,80,96,128,256)
    $count = [BitConverter]::ToUInt16($ico, 4)
    for ($i = 0; $i -lt $count; $i++) {
        $entry = 6 + 16 * $i
        $size = if ($ico[$entry]) { [int]$ico[$entry] } else { 256 }
        if ($size -notin $sizes) { continue }
        $length = [BitConverter]::ToUInt32($ico, $entry + 8)
        $offset = [BitConverter]::ToUInt32($ico, $entry + 12)
        $png = [byte[]]::new($length)
        [Array]::Copy($ico, [int]$offset, $png, 0, [int]$length)
        if ([BitConverter]::ToString($png, 0, 8) -ne '89-50-4E-47-0D-0A-1A-0A') { throw "ICO frame is not PNG: $size" }
        foreach ($suffix in '', '_altform-unplated', '_altform-lightunplated') {
            [IO.File]::WriteAllBytes((Join-Path $Directory "Square44x44Logo.targetsize-$size$suffix.png"), $png)
        }
        $sizes = @($sizes | Where-Object { $_ -ne $size })
    }
    if ($sizes.Count) { throw "Missing ICO sizes: $sizes" }
}
New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
$OutputDirectory = (Resolve-Path -LiteralPath $OutputDirectory).Path
$stage = Join-Path $OutputDirectory ('msix-stage-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stage | Out-Null
try {
    Copy-Item -LiteralPath $Executable -Destination (Join-Path $stage 'PerformanceGlass.exe')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'LICENSE'),(Join-Path $PSScriptRoot 'THIRD_PARTY_NOTICES.txt') -Destination $stage
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'store\Assets') -Destination (Join-Path $stage 'Assets') -Recurse
    # An unqualified file alone is not a scale-100 match when larger scales exist.
    foreach ($logo in 'Square44x44Logo', 'Square150x150Logo', 'StoreLogo') {
        Copy-Item -LiteralPath (Join-Path $stage "Assets\$logo.png") -Destination (Join-Path $stage "Assets\$logo.scale-100.png")
    }
    Write-TaskbarIcons (Join-Path $stage 'Assets')
    [xml]$manifest = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'store\AppxManifest.xml') -Raw -Encoding UTF8
    $manifest.Package.Identity.Name = $PackageName
    $manifest.Package.Identity.Publisher = $PackagePublisher
    $manifest.Package.Identity.Version = "$version.0"
    $manifest.Save((Join-Path $stage 'AppxManifest.xml'))
    & "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /platform:x64 /define:STORE_BUILD,SHORTCUT_HELPER /codepage:65001 "/out:$stage\StoreShortcut.exe" "$PSScriptRoot\store\StoreShortcut.cs"
    if ($LASTEXITCODE) { throw 'StoreShortcut compilation failed' }
    # Skip legacy installs even when they never wrote settings.
    [DateTime]::UtcNow.Ticks | Set-Content -Encoding ASCII -LiteralPath (Join-Path $stage 'shortcut-build.txt')
    # The same names are used for Partner Center reservations and Windows shell entries.
    foreach ($row in Import-Csv -Encoding UTF8 -LiteralPath (Join-Path $PSScriptRoot 'store\titles.csv')) {
        $folder = New-Item -ItemType Directory -Force -Path (Join-Path $stage ("Strings\" + $row.Language))
        $title = [Security.SecurityElement]::Escape($row.Title)
        '<root><data name="AppTitle" xml:space="preserve"><value>' + $title + '</value></data></root>' |
            Set-Content -Encoding UTF8 -LiteralPath (Join-Path $folder.FullName 'Resources.resw')
    }
    & $makePri new /pr $stage /cf (Join-Path $PSScriptRoot 'store\priconfig.xml') /mn (Join-Path $stage 'AppxManifest.xml') /of (Join-Path $stage 'resources.pri')
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath (Join-Path $stage 'resources.pri'))) {
        throw 'アイコンのリソースインデックスを作成できませんでした。'
    }
    $output = Join-Path $OutputDirectory "PerformanceGlass-$version-x64.msix"
    & $makeAppx pack /d $stage /p $output /o
    if ($LASTEXITCODE -ne 0) { throw 'MSIXパッケージの検証・作成に失敗しました。' }
} finally {
    $resolvedStage = (Resolve-Path -LiteralPath $stage).ProviderPath
    if ([IO.Path]::GetDirectoryName($resolvedStage).TrimEnd('\') -ne $OutputDirectory.TrimEnd('\') -or
        $resolvedStage -ne $stage -or
        (Get-Item -LiteralPath $stage).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)) {
        throw 'MSIX作業フォルダーの場所を確認できません。'
    }
    Remove-Item -LiteralPath $resolvedStage -Recurse -Force
}
Write-Output $output
