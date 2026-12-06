# native-windows.ps1 — GitHub Actions Windows 原生 runner（.github/workflows/build-windows.yml）：編譯 fd2.exe
# （x86_64-pc-windows-gnu，GUI 子系統）、組包、原生封包自檢正反例、zip、收據。
# 對照本機的 inner-windows.sh（mingw 交叉編譯，自檢在 Wine）：目標、連結參數與反例清單相同，這裡在真的 Windows 上自檢。
# 前置：rustup 已裝鎖版工具鏈與 x86_64-pc-windows-gnu 目標、crate 已 fetch、MSYS2 mingw64 的 bin 在 PATH；
# CARGO_TARGET_DIR 指在儲存庫外，否則 remake-rs 底下多出未追蹤檔，收據的 source_dirty 會成立。
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$pk = $PSScriptRoot
$root = (Resolve-Path (Join-Path $pk '../..')).Path
$version = (Get-Content (Join-Path $root 'VERSION') -Raw).Trim()
$env:FD2_BUILD_VERSION = $version
$env:FD2_RELEASE_BUILDER = 'github-actions'
$targetDir = $env:CARGO_TARGET_DIR
if (-not $targetDir) { throw '要設 CARGO_TARGET_DIR，並指在儲存庫外' }
$targetDir = [IO.Path]::GetFullPath($targetDir)
if ($targetDir.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) { throw "CARGO_TARGET_DIR 不能在儲存庫內：$targetDir" }
$platform = 'windows-x86_64'
$triple = 'x86_64-pc-windows-gnu'
$out = Join-Path $pk "dist/$version"
$stage = Join-Path $out "stage/$platform/FD2-$version-$platform"
$patch = Join-Path $out "build/$platform/patch"
$smoke = Join-Path $out "build/$platform/smoke"
if (Test-Path $stage) { throw "組包目錄已存在：$stage" }
New-Item -ItemType Directory -Force $patch, $smoke | Out-Null

Write-Host "== 編譯（$triple，release，GUI 子系統，strip=symbols）"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = 'x86_64-w64-mingw32-gcc'
$env:CC_x86_64_pc_windows_gnu = 'x86_64-w64-mingw32-gcc'
$env:CXX_x86_64_pc_windows_gnu = 'x86_64-w64-mingw32-g++'
$env:AR_x86_64_pc_windows_gnu = 'ar'
Push-Location (Join-Path $root 'remake-rs')
try {
  # 對應 Go 的 -H=windowsgui：只加在 fd2 這支執行檔的連結，不動原始碼。
  cargo rustc --offline --locked --release -p fd2-app --bin fd2 --target $triple `
    -- -C strip=symbols -C link-arg=-Wl,--subsystem,windows 2>&1 | Tee-Object -FilePath (Join-Path $smoke 'windows-cargo-build.log')
  if ($LASTEXITCODE -ne 0) { throw "cargo 結束碼 $LASTEXITCODE" }
} finally { Pop-Location }
$binary = Join-Path $targetDir "$triple/release/fd2.exe"
if (-not (Test-Path $binary)) { throw "沒有建出 $binary" }

Write-Host '== 組包'
python (Join-Path $pk 'release.py') stage $stage --platform $platform
Copy-Item $binary (Join-Path $stage 'fd2.exe')
python (Join-Path $pk 'release.py') verify $stage --platform $platform
$exe = Join-Path $stage 'fd2.exe'
$dlls = objdump -p $exe | Select-String 'DLL Name' | ForEach-Object { $_.Line.Trim() } | Sort-Object -Unique
$info = @(
  (Get-Item $exe | Format-List Name, Length | Out-String).Trim()
  "SHA256 $((Get-FileHash $exe -Algorithm SHA256).Hash.ToLower())"
  '匯入的 DLL：'
) + $dlls
$info | Tee-Object -FilePath (Join-Path $smoke 'windows-binary.txt')
# mingw 執行期（libgcc_s、libwinpthread、libstdc++）若被動態連結，玩家的 Windows 沒有，必須在這裡擋下。
if ($dlls | Where-Object { $_ -match 'DLL Name: lib' }) { throw 'fd2.exe 動態連結了 mingw 執行期 DLL，封包沒有附' }

# 在新的空目錄執行封包自檢，240 秒逾時；回傳結束碼，stdout／stderr 寫進指定檔。
function Invoke-SelfCheck([string]$Exe, [string]$Stdout, [string]$Stderr) {
  $empty = Join-Path $env:RUNNER_TEMP ("fd2-empty-" + [guid]::NewGuid().ToString('N'))
  New-Item -ItemType Directory -Force $empty | Out-Null
  $env:FD2_PACKAGE_SELF_CHECK = '1'
  $env:XDG_DATA_HOME = Join-Path $empty 'xdg'
  try {
    $process = Start-Process -FilePath $Exe -WorkingDirectory $empty -PassThru `
      -RedirectStandardOutput $Stdout -RedirectStandardError $Stderr
    $null = $process.Handle  # 先取得 handle，結束後才讀得到 ExitCode
    if (-not $process.WaitForExit(240000)) { $process.Kill(); throw "自檢逾時：$Exe" }
    $process.WaitForExit()
    return $process.ExitCode
  } finally {
    Remove-Item Env:FD2_PACKAGE_SELF_CHECK, Env:XDG_DATA_HOME -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $empty -ErrorAction SilentlyContinue
  }
}

Write-Host '== 原生封包自檢（正例）'
$log = Join-Path $smoke 'windows-self-check.log'
$err = Join-Path $smoke 'windows-stderr.log'
$code = Invoke-SelfCheck $exe $log $err
Get-Content $log, $err -Encoding utf8
if ($code -ne 0) { throw "Windows 自檢失敗：結束碼 $code" }
if (-not (Select-String -Path $log -Encoding utf8 -SimpleMatch "FD2 $version 封裝自我檢查通過" -Quiet)) { throw '自檢紀錄缺少本版本通過訊息' }

Write-Host '== 原生封包自檢（反例：組包副本拿掉必要資產，要結束碼 1）'
$negLog = Join-Path $smoke 'windows-negative-check.log'
Set-Content -Path $negLog -Value @() -Encoding utf8
foreach ($missing in 'assets/spells.json', 'assets/editor-canonical', 'assets/scenarios/campaign_full.json') {
  $neg = Join-Path $env:RUNNER_TEMP ("fd2-negative-" + [guid]::NewGuid().ToString('N'))
  New-Item -ItemType Directory -Force $neg | Out-Null
  Copy-Item -Recurse $stage (Join-Path $neg 'pkg')
  Remove-Item -Recurse -Force (Join-Path $neg "pkg/$missing")
  $negOut = Join-Path $neg 'out.log'
  $negErr = Join-Path $neg 'err.log'
  $negCode = Invoke-SelfCheck (Join-Path $neg 'pkg/fd2.exe') $negOut $negErr
  $text = (Get-Content $negOut, $negErr -Encoding utf8) -join "`n"
  "[反例 windows 缺 $missing] 結束碼 $negCode`n$text" | Tee-Object -FilePath $negLog -Append
  if ($negCode -ne 1 -or -not (Select-String -Path $negErr -Encoding utf8 -SimpleMatch '封裝自我檢查失敗' -Quiet)) {
    throw "反例 windows 缺 $missing 沒有照預期失敗（要結束碼 1 並印出『封裝自我檢查失敗』）"
  }
  Remove-Item -Recurse -Force $neg
}

Write-Host '== zip 與收據'
$archive = Join-Path $patch "FD2-$version-$platform.zip"
python (Join-Path $pk 'release.py') zip $stage --output $archive
python (Join-Path $pk 'release.py') attest $stage --platform $platform --output $archive --log $log
Get-ChildItem $patch
