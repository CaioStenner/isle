# Fecha o Isle, guarda o exe atual como isle.exe.bak e instala o exe compilado do fork; depois abre o Isle de novo.
$origem = "C:\Users\Caio\Desktop\Claude\Projetos\isle\target\release\isle.exe"
$destino = Join-Path $env:LOCALAPPDATA "Programs\Isle\isle.exe"
if (-not (Test-Path $origem)) { Write-Host "Nao achei $origem"; exit 1 }
Get-Process isle -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2
Copy-Item $destino "$destino.bak" -Force
Copy-Item $origem $destino -Force
Start-Process $destino
Write-Host "Isle atualizado e aberto. Copia anterior: $destino.bak"
