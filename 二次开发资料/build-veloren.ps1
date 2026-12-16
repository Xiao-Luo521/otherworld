$ErrorActionPreference = "Continue"
$vs = "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools"
$vcver = "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Tools\MSVC\14.51.36231"
$sdk = "C:\Program Files (x86)\Windows Kits\10"
$sdkver = "10.0.26100.0"
$cmake = "$vs\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin"
$ninja = "$vs\Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja"

$env:CARGO_HOME = "E:\weword-data\rust\cargo"
$env:RUSTUP_HOME = "E:\weword-data\rust\rustup"
$env:CARGO_TARGET_DIR = "E:\weword-data\veloren\target"
$env:CARGO_BUILD_JOBS = "2"
$env:CARGO_INCREMENTAL = "0"
$env:WINRES_TOOLKIT_PATH = "$sdk\bin\$sdkver\x64"
$env:WindowsSdkDir = "$sdk\"
$env:WindowsSDKVersion = "$sdkver\"

$env:INCLUDE = @(
    "$vcver\include",
    "$sdk\Include\$sdkver\um",
    "$sdk\Include\$sdkver\shared",
    "$sdk\Include\$sdkver\winrt",
    "$sdk\Include\$sdkver\ucrt"
) -join ";"

$env:LIB = @(
    "$vcver\lib\x64",
    "$sdk\Lib\$sdkver\um\x64",
    "$sdk\Lib\$sdkver\ucrt\x64"
) -join ";"

$env:PATH = @(
    "$vcver\bin\Hostx64\x64",
    "$cmake",
    "$ninja",
    "$sdk\bin\$sdkver\x64",
    $env:CARGO_HOME + "\bin",
    $env:PATH
) -join ";"

Set-Location "E:\weword-data\veloren"
& "$env:CARGO_HOME\bin\cargo.exe" build --locked -p veloren-voxygen --bin veloren-voxygen
exit $LASTEXITCODE
