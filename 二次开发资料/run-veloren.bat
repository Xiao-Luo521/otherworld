@echo off
cd /d E:\weword-data\veloren
set HTTPS_PROXY=
set HTTP_PROXY=
set https_proxy=
set http_proxy=
start "Veloren" target\debug\veloren-voxygen.exe
