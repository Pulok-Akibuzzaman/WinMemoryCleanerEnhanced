# Windows Memory Cleaner Enhanced (WinMemoryCleanerEnhanced)

[![](https://img.shields.io/badge/WINDOWS-10%20%E2%80%93%2011-blue?style=for-the-badge)](#windows-memory-cleaner-enhanced-winmemorycleanerenhanced) [![](https://img.shields.io/badge/RUST-GPUI%20(iGPU)-orange?style=for-the-badge)](#windows-memory-cleaner-enhanced-winmemorycleanerenhanced) [![](https://img.shields.io/github/license/IgorMundstein/WinMemoryCleaner?color=2ea44f&style=for-the-badge)](/LICENSE)

> **Credits & Original Project:** Originally created and developed by **[Igor Mundstein](https://github.com/IgorMundstein)** ([WinMemoryCleaner Repository](https://github.com/IgorMundstein/WinMemoryCleaner)).  
> **Enhanced Edition (v4.0.0+):** Completely rewritten in **Rust** with **GPUI** (iGPU-accelerated UI, zero .NET dependency, ultra-low RAM footprint), inspired by [Arke](https://github.com/Koimsurai/Arke), with assistance from **Antigravity**.

WinMemoryCleanerEnhanced is a free, native Rust RAM cleaner that optimizes Windows memory areas using direct Win32/NT API calls. Built with **GPUI** for smooth iGPU-accelerated rendering and deterministic memory management, this portable application requires no .NET Framework or installation; however, it needs administrator privileges for deep system-level memory cleaning.

[![](./docs/assets/images/main-window-enhanced.png)](#windows-memory-cleaner-enhanced-winmemorycleanerenhanced)

## 💾 Download

[![](https://img.shields.io/github/v/release/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced?style=for-the-badge&label=Release&color=blue)](https://github.com/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced/releases/latest/download/WinMemoryCleanerEnhanced.exe)

WinMemoryCleanerEnhanced is distributed as both a **Portable** executable (`WinMemoryCleanerEnhanced.exe` / `.zip`) and a **Windows Installer** (`WinMemoryCleanerEnhanced-Setup.exe`). Simply download your preferred package and run it with administrator privileges.

- **Portable:** 👉 **[Download WinMemoryCleanerEnhanced.exe](https://github.com/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced/releases/latest/download/WinMemoryCleanerEnhanced.exe)** (or **[WinMemoryCleanerEnhanced.zip](https://github.com/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced/releases/latest/download/WinMemoryCleanerEnhanced.zip)**)
- **Installer:** 👉 **[Download WinMemoryCleanerEnhanced-Setup.exe](https://github.com/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced/releases/latest/download/WinMemoryCleanerEnhanced-Setup.exe)**
- **All Releases:** Browse all versions and `checksums.txt` on the **[Releases Page](https://github.com/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced/releases/latest)**

## 🚀 Features

| Feature | Description |
|:---|:---|
| **Always&nbsp;on&nbsp;Top** | Pins the main application window so it is always visible above other windows. |
| **Auto&nbsp;Optimization** | Set the app to clean memory automatically, either by period (`Every X hours`) or when free physical RAM drops below a specified threshold (`When free physical memory is below X percent`). |
| **Auto&nbsp;Update** | Automatically checks for new versions every 24 hours to keep the application up to date. |
| **Close&nbsp;after&nbsp;Optimization** | The application will automatically close after a memory optimization is completed. |
| **Close&nbsp;to&nbsp;Notification&nbsp;Area** | Minimizes the app to the system tray instead of closing when the 'X' button is clicked. |
| **Compact&nbsp;Mode** | Collapse the main window into a minimal view for at-a-glance monitoring. |
| **Font&nbsp;Size&nbsp;Adjustment** | Customize the font size for different screen sizes and resolutions. |
| **Global&nbsp;Hotkey** | Trigger an optimization instantly from anywhere with a customizable hotkey (default `CTRL+SHIFT+M`). |
| **Hotkey&nbsp;Toggle** | Enable or disable the global optimization hotkey independently. |
| **Multi-Language&nbsp;Support** | Albanian, Arabic, Bulgarian, Chinese (Simplified), Chinese (Traditional), Dutch, English, French, German, Greek, Hebrew, Hungarian, Indonesian, Irish, Italian, Japanese, Korean, Macedonian, Norwegian, Persian, Polish, Portuguese (Brazil), Portuguese (Portugal), Russian, Serbian (Cyrillic), Serbian (Latin), Slovenian, Spanish, Thai, Turkish, and Ukrainian. |
| **Working&nbsp;Set&nbsp;Exclusions** | Exclusions skip only per-process working-set trimming; other selected global memory cleanups and automatic optimization remain unaffected. |
| **Run&nbsp;on&nbsp;Low&nbsp;Priority** | Limits the app's resource usage by reducing its process priority. This may increase optimization time but can prevent system freezes. |
| **Run&nbsp;on&nbsp;Startup** | Automatically starts the application when Windows boots by creating a task in the Windows Task Scheduler. |
| **Show&nbsp;Optimization&nbsp;Notifications** | Display system tray notifications after each optimization, showing the reason and amount of memory freed. |
| **Show&nbsp;Virtual&nbsp;Memory** | Displays virtual memory (page file) usage in the main window and system tray text. |
| **Start&nbsp;Menu&nbsp;Shortcut** | Automatically creates a Start Menu shortcut for quick access to the application. |
| **Start&nbsp;Minimized** | The application will start minimized directly to the system tray. A single-click on the tray icon restores it. |
| **Tray&nbsp;Icon&nbsp;Customization** | Customize tray icon colors (background, text, warning, danger, optimizing), display memory usage, set threshold levels, and enable middle-click optimization. |

### ↕️ Compact Mode

The Compact Mode feature allows you to collapse the main window into a minimal view for at-a-glance monitoring. By clicking the arrow next to the minimize button, the UI shrinks to show only the most essential memory statistics and controls. This mode is ideal for users who want to keep an eye on their system’s memory usage without occupying much screen space. Toggle Compact Mode on or off at any time to suit your workflow.

[![](./docs/assets/images/main-window-compact-enhanced.png)](#%EF%B8%8F-compact-mode)

### 🔔 System Tray (Notification Area)

The application provides quick access and information directly from the system tray.

- **Menu**: A right-click menu offers quick access to trigger an optimization or exit the application.

  - Optimize
  - Exit
 
- **Notification**: After an optimization, a notification appears showing the reason and the approximate amount of memory that was freed.

  [![](./docs/assets/images/notification.png)](#-system-tray-notification-area)

- **Tray Icon Customization**: The tray icon can be configured to:

  - Customize background, danger, optimizing, text, and warning colors
  - Display real-time physical memory usage instead of the app logo
  - Enable middle mouse click to trigger optimization
  - Set danger and warning level thresholds that automatically change icon colors
  - Use transparent background when showing memory usage
  - Visual rotation effect during optimization

## 🧬 Technical Deep Dive: How It Works

WinMemoryCleanerEnhanced provides a user-friendly interface for powerful, documented Windows API functions. There are no tricks or secrets—just direct access to the tools needed to manage your system's memory effectively. Each cleaning function targets a specific memory area, and its availability depends on your Windows version.

Here’s a breakdown of what each function does and the minimum supported Windows version required to use it:

| Memory Area | Description | Windows | Server |
| :--- | :--- | :---: | :---: |
| **Combined&nbsp;Page&nbsp;List** | Flushes memory blocks from the page-combining list, a memory-saving feature in modern Windows that merges identical pages of memory. | 8+ | 2012+ |
| **Modified&nbsp;File&nbsp;Cache** | Flushes the volume file cache to disk for all fixed drives, ensuring all pending writes are committed. | XP+ | 2003+ |
| **Modified&nbsp;Page&nbsp;List** | Writes unsaved pages from RAM to disk and moves the now-saved pages to the standby list. | Vista+ | 2008+ |
| **Registry&nbsp;Cache** | Flushes registry hives from memory. Hives are logical groups of keys and values that are loaded into memory when the OS starts or a user logs in. | 8.1+ | 2012+ |
| **Standby&nbsp;List** | Clears the entire Standby List, which contains cached data from closed applications. This aggressive method frees the maximum amount of cached RAM for demanding tasks. | Vista+ | 2008+ |
| **Standby&nbsp;List&nbsp;(low&nbsp;priority)** | Clears only the lowest-priority pages from the Standby List. This gentle method frees some cached RAM without removing data that Windows considers more important. | Vista+ | 2008+ |
| **System&nbsp;File&nbsp;Cache** | Flushes the cache Windows uses for its system files, trimming it to release memory. Useful for refreshing the system’s state before launching a memory-intensive application. | XP+ | 2003+ |
| **Working&nbsp;Set** | Removes memory from all user-mode and system working sets, forcing processes (like games or browsers that hoard memory) to release non-essential RAM. This can reduce stutter and improve responsiveness. | XP+ | 2003+ |

## 🔴 The Problem: Inefficient Memory Management

Modern operating systems are good at managing memory, but they aren't perfect. Over time, RAM can become cluttered with cached data from closed applications (**Standby List**) or held unnecessarily by running processes (**Working Set**). This leads to system slowdowns, stuttering in applications, and reduced responsiveness, especially on systems with limited RAM.

The market for PC utilities is plagued by "RAM boosters" that use deceptive tricks and offer no real, verifiable benefits, creating deep-seated skepticism among users.

## ✅ The Solution: A Transparent, Evidence-Based Tool

WinMemoryCleanerEnhanced is the antidote to "snake oil" utilities. It does not use undocumented hacks or harmful tricks. Instead, it provides a clean, user-friendly interface to powerful, **native Windows API functions** that give you direct control over your system's memory. It is a tool built on transparency, proof, and respect for the user.

## 🔎 Proof of Concept: See It Work Yourself

Don't take our word for it. You can verify the effects of this tool using Windows' own **Resource Monitor**.

1. Open Resource Monitor (search `resmon.exe` in the Start Menu).
2. Go to the **Memory** tab. Observe the blue "Standby" portion of the bar. This is RAM used for caching files from closed programs.
3. Now, open and close a few large applications (a game, a browser, Photoshop). Watch the blue "Standby" section grow.
4. In WinMemoryCleanerEnhanced, select **only the `Standby List`** and click `Optimize`.
5. Watch the Resource Monitor again. The blue "Standby" memory will instantly drop, and the light green "Free" memory will increase by the same amount.

This is a direct, verifiable demonstration that the application converts cached memory into truly free memory, ready for your next task.

## 🔒 Trust & Integrity

We understand that users are rightfully skeptical of system utilities. This project is built on a foundation of verifiable trust and transparency.

### 🔑 Automated & Secure Builds (CI/CD)

Every official release of WinMemoryCleanerEnhanced is built, signed, and published automatically by a **CI/CD pipeline using GitHub Actions**. The entire process is defined in the public [release.yml](/.github/workflows/release.yml) workflow file in this repository. This ensures that the distributed executables are compiled directly from the source code hosted on GitHub, eliminating the potential for manual error or intervention.

### 🔑 Verifiable Code Signing

Since version 3.0.0, we have been digitally signing our files through [SignPath.io](https://about.signpath.io/product/open-source) using a free certificate provided under the [SignPath Terms of Use](https://signpath.org/terms). The project received the certificate in recognition of its popularity and public value in the open-source community. This process ensures that we distribute authentic files that have not been tampered with.

A digital signature proves two things:
* **Authenticity:** The publisher of the file is who they say they are.
* **Integrity:** The file has not been altered or tampered with since it was signed.

You can verify the signature by right-clicking the `.exe` -> `Properties` -> `Digital Signatures`

[![](./docs/assets/images/digital-signature.png)](#-trust--integrity)

### 🔑 Microsoft Defender SmartScreen

Even with a valid digital signature, Microsoft Defender SmartScreen may initially flag a new release with a "Windows protected your PC" warning.

[![](./docs/assets/images/microsoft-defender-smart-screen.png)](#-microsoft-defender-smartscreen)

This happens because the application is new and has not yet built a strong reputation with Microsoft. This is a standard, reputation-based security measure. By running the app, you help it build a positive reputation, which will cause this warning to disappear more quickly for other users. We appreciate your trust and understanding.

### 🔑 Independent Security Scans

Each new version is automatically submitted for analysis to leading security platforms, including VirusTotal and Hybrid Analysis, to ensure it is free from threats.

## 💻 Automation & Deployment

You must run these headless operations with administrator privileges.

### 🔳 Console Mode

Run optimizations headlessly for scripting and automation (~1–2 MB RAM):

```cmd
{path}\WinMemoryCleanerEnhanced.exe --clean
```

### ⚙️ Windows Service Mode

For continuous, hands-off optimization, register and run the executable as a Windows Service (`--service` entry point):

```cmd
sc create WinMemoryCleanerEnhanced binPath= "\"{path}\WinMemoryCleanerEnhanced.exe\" --service" start= auto
sc start WinMemoryCleanerEnhanced
```

## 🔧 Troubleshooting

### ⚠️ Application flagged as Malware/Virus:

One of the reasons for this **false alarm** is that the application adds entries to the registry and creates a scheduled task to run at startup. Windows doesn't suggest letting applications with administrator privileges run at startup. I understand that, but this is the required method for this functionality. I apologize, but the application cannot perform a deep memory clean without administrator privileges.

This is a common issue that persists with every new app version. I constantly submit the executable to Microsoft. Usually, it takes up to 72 hours for Microsoft to remove the detection.

**Solutions:**

- **Quick workaround:** Add an exclusion to your antivirus app allowlist or to [Windows Security](https://support.microsoft.com/en-us/windows/add-an-exclusion-to-windows-security-811816c0-4dfd-af4a-47e4-c301afe13b26).
- **Manual download & replacement:** If auto-update fails or you need a verified build, download the latest standalone `WinMemoryCleanerEnhanced.exe` directly from the [Download](#-download) section or the [Releases](https://github.com/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced/releases/latest) page and manually replace your existing executable. Run the new file as administrator.
- **Long-term solution:** Please submit the application executable to Microsoft for malware analysis to help reduce false positives: [submit for analysis](https://www.microsoft.com/en-us/wdsi/filesubmission).

#### Verify & replace executable (safe replacement)

If you suspect the binary is corrupted, tampered, or the auto-update fails, follow these safe-replacement steps.

- Simple (non-technical):

  1. Download the latest release from the **Download** section above or the Releases page on GitHub.
  2. Right-click the downloaded file → **Properties** → **Digital Signatures** and verify the signer and timestamp.
  3. Rename your current `WinMemoryCleanerEnhanced.exe` to `WinMemoryCleanerEnhanced.exe.bak` (backup).
  4. Move the new `WinMemoryCleanerEnhanced.exe` into place and run it as administrator.
  5. If the new version works, delete the `.bak`. To roll back, restore the `.bak` file.

- Advanced (recommended best practices):

  1. Export current settings (registry): `reg export "HKLM\Software\WinMemoryCleaner" WinMemoryCleanerEnhanced-reg-backup.reg`
  2. Download the official release and obtain the published SHA256 from the release notes (if provided).
  3. Verify the file hash:

     ```powershell
     Get-FileHash .\WinMemoryCleanerEnhanced.exe -Algorithm SHA256
     ```

-   4. Verify the Authenticode signature:
  
     ```powershell
     Get-AuthenticodeSignature .\WinMemoryCleanerEnhanced.exe
     ```

     Confirm `Status` is `Valid` and signer is expected.

  5. Stop running instances (and scheduled task if present) before replacing:

     ```powershell
     Stop-Process -Name WinMemoryCleanerEnhanced -ErrorAction SilentlyContinue
     ```

  6. Backup and replace safely:

     ```powershell
     Move-Item .\WinMemoryCleanerEnhanced.exe WinMemoryCleanerEnhanced.exe.bak
     Copy-Item C:\path\to\downloaded\WinMemoryCleanerEnhanced.exe .\
     Start-Process .\WinMemoryCleanerEnhanced.exe -Verb RunAs
     ```

  7. Check Event Viewer (`eventvwr` → Windows Logs → Application) for errors. Roll back by restoring the `.bak` and re-enabling tasks if needed.

### 🔄 Reset to Factory Defaults

**⚠️ Use this to restore factory defaults** - If the app keeps crashing, won't open, or is stuck in a loop, this will terminate frozen windows, disable auto-update, and restore the application to its factory default state.

**What happens when you reset to factory defaults:**

- All your custom settings are reverted to the application's factory defaults (your language choice is preserved)
- Any frozen or stuck app windows will be closed
- Auto-update is turned off and must be re-enabled manually in the application settings
- The app returns to its original state

**Command to run (one-line)**

```cmd
{path}\WinMemoryCleanerEnhanced.exe /Reset
```

**Step-by-step (guided)**

1. Click **Start**, type `cmd`.
2. Right-click **Command Prompt** → **Run as administrator**.
3. Type (or drag-and-drop) the full path to `WinMemoryCleanerEnhanced.exe`, then type a space and add `/Reset`.

   Example:

   ```cmd
   "C:\Downloads\WinMemoryCleanerEnhanced.exe" /Reset
   ```

   > **💡 TIP:** Drag and drop `WinMemoryCleanerEnhanced.exe` into the Command Prompt — it inserts the full path. If the path contains spaces, enclose it in double quotes before adding ` /Reset`.

4. Press **Enter**.
5. The app will reset and close. Open it normally to use it again.

### 📋 View Application Logs

All optimization activities and essential operations are logged to the Windows Event Viewer for a transparent audit trail.

**Steps to view logs:**
1. Press **Win + R**, type **eventvwr**, and press Enter
2. Navigate to `Windows Logs > Application`
3. Look for events with the source name **Windows Memory Cleaner Enhanced**

[![](./docs/assets/images/windows-event-log.png)](#-logs)

## 🛠️ Complementary Tools

While **Windows Memory Cleaner Enhanced** excels at efficiently managing and freeing up memory, the following tools can provide even deeper insights into your system's memory usage and help with advanced troubleshooting:

### 🔧 [Process Explorer](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer)

An advanced task manager from Microsoft Sysinternals that goes beyond what's available in Windows Task Manager. It provides comprehensive information about processes, including their memory usage, handles, and DLLs. Useful for identifying specific applications or services that might be consuming excessive memory.

### 🔧 [RAMMap](https://learn.microsoft.com/en-us/sysinternals/downloads/rammap)

A powerful physical memory usage analysis utility from Microsoft Sysinternals. RAMMap provides detailed, real-time information about how Windows is allocating physical memory, including how much is in use by processes, drivers, the kernel, and various cached data. **It also contains some cleaning features that address certain memory areas similar to Windows Memory Cleaner Enhanced.** It's an excellent tool to use alongside WinMemoryCleanerEnhanced to understand precisely *where* memory is being used before and after an optimization.

## ❓ Frequently Asked Questions (FAQ)

### 💭 Is this app still useful on modern PCs, and how is it not 'snake oil'?

This is an excellent question that gets to the core of this project's philosophy.

**The short answer:** Yes, it's still useful for a massive number of users, and it's the opposite of snake oil because it's built on transparency and verifiable proof.

**The longer answer:** We've all been burnt. The PC utility market has a dark history of deceptive "boosters" that preyed on users' frustrations. They were the T-Virus of the software world, promising performance but often making things worse with shady, undocumented tricks. That history creates a lot of justified prejudice.

WinMemoryCleanerEnhanced is the **antivirus serum**. It's not a magical cure-all, but a targeted, clean, and honest tool. Here's why it's different and still relevant:

* **It's for the Majority, Not Just the Elite:** While a brand-new PC with 64GB of RAM might not see a dramatic difference, that's not the reality for the average user. To understand what typical PCs look like, we can look at the Steam Hardware & Software Survey, which collects data from millions of gamers worldwide. According to this survey, the most common amount of RAM is just 16GB. This tool is built for that majority: the student with an 8GB laptop, the gamer on a budget with 16GB, and the developer running multiple virtual machines who needs to reclaim every last megabyte to keep their system running smoothly.
* **It Gives You Control:** Modern Windows is good at memory management, but it's automated. It doesn't know you're about to launch a massive game and need all available RAM *right now*. This tool lets you make that decision yourself by clearing cached memory (the Standby List) on demand.
* **It's Verifiable:** As shown in the "Proof of Concept" section, you don't have to trust us blindly. You can use Windows' own tools to see the app working in real-time. We're not hiding anything.
* **It's Built on Honesty:** The code is open-source, and every function it performs is a documented, native Windows API call. We are simply providing a safe and easy-to-use interface for powerful system maintenance tasks that already exist.

This project exists to serve the users who were left behind by the march of technology, and to restore faith that a utility can be both effective and honest.

### 💭 What is the architecture?

- **100% Rust Workspace** (`crates/core`, `crates/platform`, `crates/app`) — zero .NET Framework or CLR overhead
- **GPUI** (`gpui-pre` Direct3D 11 iGPU-accelerated rendering) with Dark & Light themes
- Direct Win32 & NT API calls (`NtSetSystemInformation`, `EmptyWorkingSet`, `SetSystemFileCacheSize`, `DeviceIoControl`, `GlobalMemoryStatusEx`)
- Portable single native executable with compile-time embedded themes and all 31 localizations
- Automatic self working-set trimming (`EmptyWorkingSet`) after optimization and at startup

### 💭 Where does the app save the settings?

Settings are stored as JSON in `%APPDATA%\WinMemoryCleanerEnhanced\settings.json`.

### 💭 Why has the app been flagged as Malware/Virus and blocked by Windows Defender, SmartScreen, or Antivirus?

One of the reasons for this **false alarm** is that the application adds entries to the registry and creates a scheduled task to run at startup. Windows doesn't suggest letting applications with administrator privileges run at startup. I understand that, but this is the required method for this functionality. I apologize, but the application cannot perform a deep memory clean without administrator privileges.

That's a common issue that persists with every new app version. I constantly submit the executable to Microsoft. Usually, it takes up to 72 hours for Microsoft to remove the detection.
It helps if more users [submit the app for malware analysis](https://www.microsoft.com/en-us/wdsi/filesubmission)

Meanwhile, as a workaround, you can [add an exclusion to Windows Security](https://support.microsoft.com/en-us/windows/add-an-exclusion-to-windows-security-811816c0-4dfd-af4a-47e4-c301afe13b26)

## 💻 Command Line Interface & Automation

WinMemoryCleanerEnhanced can be run headless from scripts, batch files, shortcuts, or Windows Task Scheduler.

### Available Switches

| Argument | Description |
|:---|:---|
| `--clean`, `--optimize`, `--all`, `/optimize` | Runs memory optimization headlessly for all configured memory areas, prints freed RAM, and exits immediately. |
| `--silent`, `/silent` | Launches the tray/background app minimized without showing the main window. |
| `--service`, `/service` | Runs as a Windows Service (for use with `sc create` / Service Control Manager). |
| `--reset`, `/reset` | Resets `settings.json` to factory defaults. |

### Automating Optimization on Specific App Launch

To trigger memory cleanup whenever a specific application (such as a game or IDE) starts:
1. Open **Windows Task Scheduler** (`taskschd.msc`).
2. Create a new task with **Run with highest privileges**.
3. Under **Triggers**, choose **On an event**:
   - Log: `Security`
   - Source: `Microsoft Windows security auditing`
   - Event ID: `4688` (A new process has been created; requires "Audit Process Creation" enabled in Local Security Policy).
4. Under **Actions**, set:
   - Action: `Start a program`
   - Program: `C:\Path\To\WinMemoryCleanerEnhanced.exe`
   - Arguments: `/Silent /StandbyList /SystemFileCache` (or `/All`)

---

## 🧠 Understanding Physical RAM vs. Virtual Memory

- **Physical Memory (RAM):** The actual hardware RAM installed on your motherboard. WinMemoryCleanerEnhanced actively trims process working sets and purges cached standby lists to free physical RAM so new tasks have immediate headroom without disk paging.
- **Virtual Memory / Commit Charge:** Virtual memory represents the total address space committed by the operating system and running applications backed by RAM and pagefiles. Windows manages virtual memory allocation strictly: memory pages cannot simply be "wiped" without closing the processes that allocated them or paging them to disk.
- **Automatic Optimization Threshold:** The auto-optimization slider configures **"When free physical memory is below X percent"**. For example, setting this to 20% means optimization automatically runs when free physical RAM drops below 20% (i.e., when physical RAM usage exceeds 80%).

---

## 🛠️ Building & Publishing from Source

WinMemoryCleanerEnhanced is implemented as a native Rust workspace with zero .NET runtime dependencies.

### Prerequisites

- Windows 10 / 11 (x64)
- Rust `1.100.1` (selected automatically by `rust-toolchain.toml`)
- GNU Windows target: `rustup target add x86_64-pc-windows-gnu`
- Windows SDK / DirectX shader compiler (`fxc.exe`) for a GPUI release build

The repository is configured to use `x86_64-pc-windows-gnu`. Debug builds do not require an MSVC `link.exe` installation.

### Build and test

```powershell
git clone https://github.com/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced.git
cd WinMemoryCleanerEnhanced
rustup override set 1.100.1-x86_64-pc-windows-gnu
cargo test --workspace
cargo check --workspace
cargo build -p wmc-app
```

Debug executable:

```text
target\debug\wmc-app.exe
```

### Portable release build

A release build requires `fxc.exe` from a Windows SDK installation:

```powershell
cargo build --release -p wmc-app
Copy-Item target\release\wmc-app.exe WinMemoryCleanerEnhanced.exe
Compress-Archive -Path WinMemoryCleanerEnhanced.exe, README.md, CHANGELOG.md, LICENSE `
    -DestinationPath WinMemoryCleanerEnhanced.zip -Force
Get-FileHash -Algorithm SHA256 WinMemoryCleanerEnhanced.exe
```

The standalone executable and ZIP can be distributed without a separate Rust, .NET, or Visual C++ runtime installation. Installer generation remains available through `installer\setup.iss` and Inno Setup.

### Benchmark summary (this workspace)

Measured on the current development machine:

| Check | Result |
|:---|---:|
| Workspace debug build | `8.01 s` after dependency compilation |
| Core unit tests | `5/5` passed |
| Platform unit tests | `1/1` passed |
| App unit tests | `0` tests; executable compile validated |
| Workspace test suite | `6/6` tests passed |
| Release build | Blocked locally until `fxc.exe` is available |

Use `cargo test --workspace --quiet` for a repeatable local test benchmark. For release startup and RAM measurements, run the final signed portable executable in Windows and compare Windows Task Manager / Resource Monitor before and after optimization.

## 🌐 Translation

If you're a native speaker of a language other than English, you can contribute by translating the [English.json](/resources/Localization/English.json) file.

**Please note:** Translated texts should be provided in **lowercase**. The application will automatically handle capitalization as needed for the user interface.

### 🔬 How to Test Your Translation

You can test any translation by creating a file alongside the executable:

1. Visit [https://ss64.com/locale.html](https://ss64.com/locale.html) to get the **locale description** for your language.
2. Save your translation as **{locale-description}.json** using **UTF-8** character encoding.
3. Launch the application. If successful, the new language and your changes will be visible.
4. Once tested, please either submit a pull request or submit the file via the **[Translation Request](https://github.com/IgorMundstein/WinMemoryCleaner/issues/new?template=translation_request.yml)** issue template.

### 👨‍💻 For Developers

If you are a software developer, you can integrate the new file directly into the project:

1. Add the new file to the `Resources\Localization` folder.
2. Change the file's **Build Action** property to `Embedded Resource`.
3. Rebuild and run the `WinMemoryCleaner` project.

When new versions require translation updates, we may use AI tools to provide a baseline. We always value and encourage contributions from native speakers to refine and perfect these translations.

| Language | Contributor(s) | Language | Contributor(s) |
|:---|:---|:---|:---|
| 🇦🇱&nbsp;Albanian | [Omer Rustemi](https://github.com/omerrustemicode) | 🇯🇵&nbsp;Japanese | [dai](https://github.com/dai) |
| 🇸🇦&nbsp;Arabic | [Abderraouf FELLAHI](https://github.com/flh-raouf), [Abdulmajeed Al-Rajhi](https://github.com/Abdulmajeed-Alrajhi) | 🇰🇷&nbsp;Korean | [VenusGirl](https://github.com/VenusGirl) |
| 🇧🇬&nbsp;Bulgarian | [Konstantin](https://github.com/constantinejc) | 🇲🇰&nbsp;Macedonian | [Dimitrij Gjorgji](https://github.com/Cathadox) |
| 🇨🇳&nbsp;Chinese&nbsp;(Simplified) | [KaiHuaDou](https://github.com/KaiHuaDou), [Kun Zhao](https://github.com/kzhdev), [Rayden](https://github.com/raydenake22) | 🇳🇴&nbsp;Norwegian | [Dan](https://github.com/danorse) |
| 🇨🇳&nbsp;Chinese&nbsp;(Traditional) | [Rayden](https://github.com/raydenake22), [rtyrtyrtyqw](https://github.com/rtyrtyrtyqw) | 🇮🇷&nbsp;Persian | [Kavian](https://github.com/KavianK) |
| 🇳🇱&nbsp;Dutch | [Jesse](https://github.com/dragonhuntermc), [hax4dazy](https://github.com/hax4dazy) | 🇵🇱&nbsp;Polish | [Patryk](https://github.com/Fresta56) |
| 🇫🇷&nbsp;French | [William VINCENT](https://github.com/wixaw) | 🇵🇹&nbsp;Portuguese&nbsp;(Portugal) | AI |
| 🇩🇪&nbsp;German | [Calvin](https://github.com/Slluxx), [Niklas Englmeier](https://github.com/iamniklas), [Steve](https://github.com/uDEV2019) | 🇷🇺&nbsp;Russian | [Ruslan](https://github.com/ruslooob) |
| 🇬🇷&nbsp;Greek | [Theodoros Katsageorgis](https://github.com/tkatsageorgis) | 🇷🇸&nbsp;Serbian (Cyrillic & Latin) | [Dragoš Milošević](https://github.com/DragorMilos), [Radoš Milićev](https://github.com/rammba) |
| 🇮🇱&nbsp;Hebrew | [Eliezer Bloy](https://github.com/eliezerbloy) | 🇸🇮&nbsp;Slovenian | [Jadran Rudec](https://github.com/JadranR) |
| 🇭🇺&nbsp;Hungarian | [gycsisz](https://github.com/gycsisz) | 🇪🇸&nbsp;Spanish | [Ajneb Al Revés](https://github.com/AjnebAlReves), [Fran](https://github.com/FrannDzs) |
| 🇮🇩&nbsp;Indonesian | [Mochammad Misbahus Surur](https://github.com/Eskeyz), [Minids](https://github.com/tdnphantom) | 🇹🇭&nbsp;Thai | [nongice](https://github.com/21icepril) |
| 🇮🇪&nbsp;Irish | [Happygolucky254](https://github.com/Happygolucky254) | 🇹🇷&nbsp;Turkish | [Rıza Emet](https://github.com/rizaemet), [Viollje](https://github.com/Viollje) |
| 🇮🇹&nbsp;Italian | [Michele](https://github.com/wintrymichi) | 🇺🇦&nbsp;Ukrainian | [Riebi](https://github.com/RieBi), [Oleksandr](https://github.com/Mariachi1231) |

## 👤 Original Author & Contributions

**Windows Memory Cleaner** was originally developed and maintained by **[Igor Mundstein](https://github.com/IgorMundstein)**.

> *In the past, I faced challenges with the proper hardware and software needed to fully enjoy technology and gaming. It was a constant battle to squeeze every last drop of performance out of a limited machine.*  
> *Although I may not rely on this tool as much as I once did, I continue to maintain it in my free time for a simple reason: to assist others who still encounter similar challenges. This project is a contribution to the field of technology and a tribute to the wonderful open-source community that supports us all.*

If you find this application helpful, please consider supporting the original creator:

| 💰 Cash | 🪙 Crypto |
| :--- | :--- |
| [Sponsor Igor on GitHub](https://github.com/sponsors/IgorMundstein) | [Bitcoin (BTC)](https://www.blockchain.com/btc/address/bc1qu884q5r2uqugvdhyk8l6waakumeve7jykqp7ap) |
| [Buy Igor a coffee on Ko-fi](https://ko-fi.com/igormundstein) | [Ethereum (ETH)](https://www.blockchain.com/explorer/addresses/eth/0xb71A94733B0578D155D9A765E0d2C4dA0f44156d) |

### 🤖 Enhanced Edition Credits

The **Enhanced** edition features standalone single-executable packaging, UI layout optimizations, window sizing refinements, and modernization engineered with pair-programming assistance from **[Antigravity](https://deepmind.google)**.
