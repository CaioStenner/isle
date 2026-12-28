# Copia a Isle Bar compilada para %USERPROFILE%\.isle-bar, abre de novo e, com -Iniciar, a poe para abrir com o Windows.
# Para desfazer o inicio automatico: Remove-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run 'Isle Bar'
param([switch]$Iniciar)
$pasta = "$env:USERPROFILE\.isle-bar"; $exe = "$pasta\isle-bar.exe"; $origem = "$PSScriptRoot\..\target\release\isle-bar.exe"
if (-not (Test-Path $origem)) { Write-Host "Nao achei $origem"; exit 1 }
Get-Process isle-bar -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 600
if (Test-Path $exe) { Copy-Item $exe "$exe.bak" -Force }
Copy-Item $origem $exe -Force
$atalho = (New-Object -ComObject WScript.Shell).CreateShortcut("$pasta\Isle Bar.lnk")
$atalho.TargetPath = $exe; $atalho.Arguments = '--watch'; $atalho.WorkingDirectory = $pasta; $atalho.Save()
if ($Iniciar) { Set-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run 'Isle Bar' "`"$exe`" --watch" }
# Pelo Explorer: sem os poderes de administrador de quem roda este script.
explorer.exe "$pasta\Isle Bar.lnk"
Write-Host 'Isle Bar instalada e aberta.'
