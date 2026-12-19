param(
    [string]$Target = "$env:LOCALAPPDATA\Programs\PdfCraft",
    [switch]$SetPdfDefault
)
$ErrorActionPreference = 'Stop'

$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$bin = Join-Path $here '程序'
if (-not (Test-Path $bin)) { Write-Host "找不到 程序 目录：$bin" -ForegroundColor Red; exit 1 }

Write-Host "安装目录：$Target"
New-Item -ItemType Directory -Force -Path $Target | Out-Null
Get-ChildItem $bin -File | ForEach-Object {
    Copy-Item $_.FullName (Join-Path $Target $_.Name) -Force
}
$exe = Join-Path $Target 'pdfcraft.exe'
$cli = Join-Path $Target 'pdfcraft-cli.exe'
$ico = Join-Path $Target 'pdf-file-icon.ico'
if (-not (Test-Path $exe)) { Write-Host "复制失败：$exe" -ForegroundColor Red; exit 1 }
if (-not (Test-Path $cli)) { Write-Host "警告：pdfcraft-cli.exe 不在 pdfcraft.exe 旁边，移除扫描标记会不可用" -ForegroundColor Yellow }

# 1) 让 PdfCraft 出现在“打开方式”里，并给 PDF 一个独立的文件图标（不改程序自身图标）
$appKey = 'HKCU:\Software\Classes\Applications\pdfcraft.exe'
New-Item -Path "$appKey\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$appKey\shell\open\command" -Name '(default)' -Value "`"$exe`" `"%1`""
Set-ItemProperty -Path $appKey -Name 'FriendlyAppName' -Value 'PdfCraft' -ErrorAction SilentlyContinue
if (Test-Path $ico) {
    New-Item -Path "$appKey\DefaultIcon" -Force | Out-Null
    Set-ItemProperty -Path "$appKey\DefaultIcon" -Name '(default)' -Value "$ico,0"
}

# 2) 桌面快捷方式
$desktop = [Environment]::GetFolderPath('Desktop')
$ws = New-Object -ComObject WScript.Shell
$lnk = $ws.CreateShortcut((Join-Path $desktop 'PdfCraft.lnk'))
$lnk.TargetPath = $exe
$lnk.WorkingDirectory = $Target
$lnk.IconLocation = "$exe,0"
$lnk.Description = 'PdfCraft（Acrobat 风格界面 / 可去除扫描全能王水印）'
$lnk.Save()

# 3) 可选：把 .pdf 默认指到 PdfCraft（没有 UserChoice 时生效；有 UserChoice 需在“设置 → 默认应用”里选一次）
if ($SetPdfDefault) {
    $progId = 'PdfCraft.Document'
    $pk = "HKCU:\Software\Classes\$progId"
    New-Item -Path "$pk\shell\open\command" -Force | Out-Null
    Set-ItemProperty -Path "$pk\shell\open\command" -Name '(default)' -Value "`"$exe`" `"%1`""
    Set-ItemProperty -Path $pk -Name '(default)' -Value 'PDF 文档'
    New-Item -Path "$pk\DefaultIcon" -Force | Out-Null
    Set-ItemProperty -Path "$pk\DefaultIcon" -Name '(default)' -Value "$ico,0"
    New-Item -Path 'HKCU:\Software\Classes\.pdf' -Force | Out-Null
    Set-ItemProperty -Path 'HKCU:\Software\Classes\.pdf' -Name '(default)' -Value $progId
    Write-Host '已把 .pdf 指向 PdfCraft；若仍由别的程序打开，请到 设置 → 默认应用 → .pdf 选 PdfCraft。' -ForegroundColor Yellow
}

# 4) 刷新图标缓存
& "$env:SystemRoot\System32\ie4uinit.exe" -show 2>$null

Write-Host ''
Write-Host '安装完成。' -ForegroundColor Green
Write-Host "程序：$exe"
Write-Host '桌面上已有 PdfCraft 快捷方式。'
Write-Host '说明：程序图标仍是原版；PDF 文件的图标已换成独立的 PDF 文件图标。'
