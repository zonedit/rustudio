# Schnellstart

## Installation

Rustudio · Pre-release

### macOS

| Chip | Datei |
|------|-------|
| Apple Silicon (M1 / M2 / M3 / M4) | `Rustudio_x.x.x_aarch64.dmg` |
| Intel | `Rustudio_x.x.x_x64.dmg` |

1. Öffnen Sie die `.dmg` und ziehen Sie **Rustudio** in den **Programme**-Ordner.
2. Starten Sie Rustudio aus dem Ordner **Programme**.

::: tip Signiert und notarisiert
Rustudio für macOS ist mit einem Apple-Developer-ID-Zertifikat signiert und von Apple notarisiert. Es lässt sich daher direkt öffnen, ohne die Gatekeeper-Einstellungen zu ändern.

Für die Textauswahl-Symbolleiste aktivieren Sie Rustudio zusätzlich unter **Systemeinstellungen → Datenschutz & Sicherheit → Bedienungshilfen**, wenn die App Sie dazu auffordert. Funktioniert die Symbolleiste nach einem Update von einer älteren Version nicht mehr, entfernen Sie den alten Rustudio-Eintrag aus dieser Liste und erteilen Sie die Berechtigung erneut.
:::

### Windows

| Architektur | Datei |
|-------------|-------|
| x64 (die meisten PCs) | `Rustudio_x.x.x_x64-setup.exe` |
| ARM64 | `Rustudio_x.x.x_arm64-setup.exe` |

Führen Sie den Installer aus und folgen Sie dem Assistenten. Starten Sie Rustudio über das Startmenü oder die Desktop-Verknüpfung.

### Linux

| Format | Architektur | Datei |
|--------|-------------|-------|
| Debian / Ubuntu | x64 | `Rustudio_x.x.x_amd64.deb` |
| Debian / Ubuntu | ARM64 | `Rustudio_x.x.x_arm64.deb` |
| Fedora / openSUSE | x64 | `Rustudio_x.x.x_x86_64.rpm` |
| Fedora / openSUSE | ARM64 | `Rustudio_x.x.x_aarch64.rpm` |
| Beliebige Distribution | x64 | `Rustudio_x.x.x_amd64.AppImage` |
| Beliebige Distribution | ARM64 | `Rustudio_x.x.x_aarch64.AppImage` |

```bash
# Debian / Ubuntu
sudo dpkg -i Rustudio_x.x.x_amd64.deb

# Fedora / openSUSE
sudo rpm -i Rustudio_x.x.x_x86_64.rpm

# AppImage (beliebige Distribution)
chmod +x Rustudio_x.x.x_amd64.AppImage
./Rustudio_x.x.x_amd64.AppImage
```

---

## Ersteinrichtung

### 1. Einstellungen öffnen

Starten Sie Rustudio und klicken Sie auf das **Zahnrad-Symbol** unten in der Seitenleiste, oder drücken Sie <kbd>Cmd/Ctrl</kbd>+<kbd>,</kbd>.

### 2. Anbieter hinzufügen

Navigieren Sie zu **Einstellungen → Anbieter** und klicken Sie auf die Schaltfläche **+**.

1. Geben Sie einen Anzeigenamen ein (z.B. *OpenAI*).
2. Wählen Sie den Anbietertyp (OpenAI, Anthropic, Google Gemini usw.).
3. Fügen Sie Ihren API-Schlüssel ein.
4. Bestätigen Sie die **Base URL** — für integrierte Typen ist der offizielle Endpoint vorausgefüllt.

::: tip
Sie können beliebig viele Anbieter hinzufügen. Jeder Anbieter verwaltet seine eigenen API-Schlüssel und Modelle unabhängig.
:::

### 3. Modelle abrufen

Klicken Sie auf **Modelle abrufen**, um die Liste der verfügbaren Modelle von der API des Anbieters zu laden. Sie können Modell-IDs auch manuell hinzufügen.

### 4. Standardmodell festlegen

Gehen Sie zu **Einstellungen → Standardmodell** und wählen Sie den Anbieter und das Modell, das neue Gespräche standardmäßig verwenden sollen.

---

## Ihr erstes Gespräch

1. Klicken Sie auf **Neuer Chat** in der Seitenleiste (oder drücken Sie <kbd>Cmd/Ctrl</kbd>+<kbd>N</kbd>).
2. Wählen Sie ein Modell aus dem Modell-Selektor oben im Chat.
3. Geben Sie eine Nachricht ein und drücken Sie <kbd>Enter</kbd>.
4. Rustudio streamt die Antwort in Echtzeit. Modelle mit Denkblöcken (z.B. Claude, DeepSeek R1) zeigen den Reasoning-Prozess in einem einklappbaren Bereich.

---

## Tastenkürzel

| Kürzel | Aktion |
|--------|--------|
| <kbd>Cmd/Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>A</kbd> | Aktuelles Fenster ein-/ausblenden |
| <kbd>Cmd/Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Alt</kbd>+<kbd>A</kbd> | Alle Fenster ein-/ausblenden |
| <kbd>Cmd/Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> | Fenster schließen |
| <kbd>Cmd/Ctrl</kbd>+<kbd>N</kbd> | Neues Gespräch |
| <kbd>Cmd/Ctrl</kbd>+<kbd>,</kbd> | Einstellungen öffnen |
| <kbd>Cmd/Ctrl</kbd>+<kbd>K</kbd> | Befehlspalette |
| <kbd>Cmd/Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>G</kbd> | API-Gateway umschalten |

---

## Daten und Backup

### Datenverzeichnisse

| Pfad | Inhalt |
|------|--------|
| `~/.rustudio/` | Anwendungszustand — Datenbank, Verschlüsselungsschlüssel, Vektor-DB, SSL-Zertifikate |
| `~/Documents/rustudio/` | Benutzerdateien — Bilder, Dokumente, Backups |

---

## Nächste Schritte

- [Anbieter konfigurieren](./providers) — KI-Anbieter hinzufügen und verwalten
- [MCP-Server](./mcp) — Externe Tools zur Erweiterung der KI-Fähigkeiten verbinden
- [API-Gateway](./gateway) — Ihre Anbieter als lokalen API-Server exponieren
