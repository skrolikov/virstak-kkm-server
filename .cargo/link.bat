@echo off
REM Wrapper to translate MSVC linker args to MinGW GCC
set "GCC=C:\Users\sergeydenisenko\mingw64\llvm-mingw-20261117-msvcrt-x86_64\bin\x86_64-w64-mingw32-gcc.exe"
set "ARGS="
set "OUTPUT="
for %%a in (%*) do (
    set "ARG=%%a"
    if "%%a"=="/NOLOGO" goto :skip
    if "%%a"=="/NXCOMPAT" goto :skip
    if "%%a"=="/DEBUG" (set "ARGS=%ARGS% -g") & goto :skip
    if "%%a"=="/OPT:REF,NOICF" (set "ARGS=%ARGS% -Wl,--gc-sections") & goto :skip
    if "%%a"=="/defaultlib:msvcrt" goto :skip
    if "%%a"=="/PDBALTPATH:%%_PDB%%" goto :skip
    if "%%~a"=="/NATVIS" goto :skip
    if "%%~a"=="/LIBPATH" goto :skip
    if "%%a:~0,6"=="/NATVI" goto :skip
    if "%%a:~0,9"=="/LIBPATH:" (set "ARGS=%ARGS% -L%%a:~9%" & goto :skip)
    if "%%a:~0,5"=="/OUT:" (set "OUTPUT=%%a:~5%" & goto :skip)
    if "%%a:~0,6"=="/PDBAL" goto :skip
    set "ARGS=%ARGS% %%a"
    :skip
)
if defined OUTPUT (
    "%GCC%" %ARGS% -o "%OUTPUT%"
) else (
    "%GCC%" %ARGS%
)
