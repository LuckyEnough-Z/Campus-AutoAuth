@echo off
setlocal enabledelayedexpansion

REM Campus-AutoAuth 构建脚本
REM 支持: dev, debug, release, portable 模式

set RUSTUP_HOME=D:\Dev\rustup
set PATH=%PATH%;D:\Dev\cargo\bin;E:\dev\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64;C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64

if "%1"=="" goto :help
if "%1"=="dev" goto :dev
if "%1"=="debug" goto :debug
if "%1"=="release" goto :release
if "%1"=="portable" goto :portable
if "%1"=="clean" goto :clean
goto :help

:dev
echo [开发模式] 启动 Tauri 开发服务器...
call npm run tauri dev
goto :end

:debug
echo [调试模式] 构建调试版本...
call npm run tauri build --debug
echo 构建完成！输出目录: src-tauri\target\debug\
goto :end

:release
echo [发布模式] 构建发布版本 (NSIS 安装包)...
call npm run tauri build
echo 构建完成！输出目录: src-tauri\target\release\bundle\
goto :end

:portable
echo [便携模式] 构建便携版...
call npm run tauri build --target portable
echo 构建完成！输出目录: src-tauri\target\release\bundle\portable\
goto :end

:clean
echo [清理] 清理构建产物...
cd src-tauri
call cargo clean
cd ..
echo 清理完成！
goto :end

:help
echo.
echo Campus-AutoAuth 构建脚本
echo ========================
echo.
echo 用法: build.bat [模式]
echo.
echo 模式:
echo   dev       - 启动开发服务器 (热重载)
echo   debug     - 构建调试版本
echo   release   - 构建发布版本 (NSIS 安装包)
echo   portable  - 构建便携版 (单个 exe)
echo   clean     - 清理构建产物
echo.
echo 示例:
echo   build.bat dev        # 启动开发环境
echo   build.bat release    # 构建安装包
echo   build.bat portable   # 构建便携版
echo.
goto :end

:end
endlocal
