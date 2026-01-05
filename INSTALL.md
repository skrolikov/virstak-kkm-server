# Open KKM Server Installation Guide

This guide explains how to build and install the Open KKM Server application.

## Prerequisites

- Windows 7 or later
- Rust toolchain (for building)
- Node.js and pnpm (for building frontend)
- NSIS (for creating installer)

## Building the Application

### Option 1: Using the build script (recommended)

```batch
build.bat
```

This will build both the backend and frontend.

### Option 2: Manual build

```batch
# Build backend
cargo build --release

# Build frontend
cd frontend
pnpm install
pnpm run build
cd ..
```

## Creating the Installer

### Prerequisites

Install NSIS from: https://nsis.sourceforge.io/Download

### Build installer

```batch
build-installer.bat
```

This will:
1. Build the application
2. Create the installer executable: `installer/OpenKKMServer-Setup.exe`

## Installing the Application

### Option 1: Using the installer (recommended)

1. Run `installer/OpenKKMServer-Setup.exe` as administrator
2. Follow the installation wizard
3. The service will be automatically registered and started

### Option 2: Manual installation

```batch
# Install service
install-service.bat

# Or manually
target\release\open-kkm-server.exe --install-service
sc start OpenKKMServer
```

## Accessing the Application

After installation:
- Web interface: http://localhost:8080
- Service name: OpenKKMServer
- Manage service: Services.msc or `sc start/stop OpenKKMServer`

## Uninstalling

### Option 1: Using Windows Add/Remove Programs

1. Go to Windows Settings > Apps > Apps & features
2. Find "Open KKM Server"
3. Click Uninstall

### Option 2: Manual uninstallation

```batch
# Uninstall service
uninstall-service.bat

# Or manually
sc stop OpenKKMServer
target\release\open-kkm-server.exe --uninstall-service
```

## Troubleshooting

### Service fails to start
- Check Windows Event Viewer for error details
- Ensure port 8080 is not used by other applications
- Run the application directly to check for errors: `open-kkm-server.exe`

### Web interface not accessible
- Verify service is running: `sc query OpenKKMServer`
- Check firewall settings
- Try accessing from different browser

### Installation fails
- Run installer as administrator
- Check available disk space
- Ensure no antivirus blocks the installation

## Development

For development, use:
```batch
run-dev.bat
```

This starts the application in development mode.