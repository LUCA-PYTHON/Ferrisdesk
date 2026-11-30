# Rust Shell

Ein Terminal, das mit **Rust** entwickelt wird. Das Projekt orientiert sich teilweise an meiner [C-Shell](https://github.com/LUCA-PYTHON/C-Shell).

Die Oberfläche läuft mit [eframe/egui](https://github.com/emilk/egui). Es gibt nur diese eine App, keine Terminal-Version.

## Funktionen

- Eigenes Fenster mit Eingabezeile direkt unter der Ausgabe, wie in einer Shell
- Eingebaute Befehle: `echo`, `pwd`, `cd`, `export`, `env`, `fm`, `help`, `exit` (mehr folgen)
- `fm [pfad]` öffnet den **Datei-Manager**: Ordnerbaum links, Texteditor daneben
- Ordner auf- und zuklappen, eine Ebene höher gehen (`..`), Dateien anlegen, umbenennen und löschen
- Editor mit Suche, Rückgängig, Auswahl mit Maus und Tastatur, Kopieren und Einfügen
- Läuft unter Windows und Linux (auch in WSL)

## Download

Unter Windows reicht die fertige `rust-shell.exe`. Es muss weder Rust noch etwas anderes installiert sein.

1. ZIP-Datei von der [Release-Seite](../../releases) laden und entpacken.
2. `rust-shell.exe` per Doppelklick starten.
3. Optional: Rechtsklick auf die Datei → *Senden an* → *Desktop (Verknüpfung erstellen)*. Bei der Verknüpfung unter *Eigenschaften* bei **Ausführen in** den eigenen Benutzerordner eintragen, sonst startet die App im Windows-Systemordner.

Windows kann beim ersten Start warnen („Der Computer wurde durch Windows geschützt“), weil die Datei nicht signiert ist: *Weitere Informationen* → *Trotzdem ausführen*. Ist **Smart App Control** aktiv, kann Windows nicht signierte Programme ganz blockieren.

## Befehle

| Befehl | Beschreibung |
|---|---|
| `echo <text>` | Gibt den Text in einer neuen Zeile aus. |
| `pwd` | Zeigt den aktuellen Pfad an. |
| `cd <pfad>` | Wechselt das Arbeitsverzeichnis. |
| `export <NAME=wert>` | Setzt eine Variable im `ShellState`. |
| `env [NAME]` | Gibt alle oder eine einzelne Variable aus. |
| `fm [pfad]` | Öffnet den Datei-Manager (siehe unten). |
| `help` oder `h` | Zeigt die Hilfe. |
| `exit` | Beendet die Shell. |

## Andere Funktionen

### String-Verarbeitung

- Doppelte Anführungszeichen (`""`) halten Leerzeichen zusammen.
- `$NAME` wird durch den Wert der Variable ersetzt, wenn das **ganze Wort** damit beginnt.
- `STRG + C` in der Eingabezeile bricht die aktuelle Eingabe ab.

Beispiele:

```bash
echo "te    st"
# Ausgabe: te    st

echo te    st
# Ausgabe: te st

export NAME=Welt
echo $NAME
# Ausgabe: Welt
```

## Datei-Manager (`fm`)

Die App startet als normales Terminal ohne Seitenleiste. Der Befehl `fm` schaltet den Datei-Manager ein:

| Eingabe | Ergebnis |
|---|---|
| `fm` | Ordnerbaum im aktuellen Ordner |
| `fm ordner` | Ordnerbaum in diesem Ordner |
| `fm datei` | Editor mit der Datei, Ordnerbaum im Ordner der Datei |
| `fm neue.txt` | Editor mit einer neuen Datei (angelegt beim Speichern) |

Der Ordnerbaum links:

- **Klick auf einen Ordner:** auf- und zuklappen (der Inhalt wird erst beim Aufklappen gelesen)
- **Klick auf eine Datei:** im Editor öffnen. Gibt es ungespeicherte Änderungen, erscheint ein Hinweis statt die Änderungen zu verwerfen.
- **`..` ganz oben:** eine Ebene höher. Der Ordner, aus dem du kommst, bleibt aufgeklappt.
- **Rechtsklick:** Neue Datei, Neuer Ordner, Umbenennen, Löschen (mit Rückfrage)
- **Refresh:** liest den Baum neu, aufgeklappte Ordner bleiben offen
- **Close:** blendet den Datei-Manager aus, die App ist wieder ein reines Terminal
- Die Breite der Seitenleiste lässt sich am Rand mit der Maus ziehen.
- Ordner stehen vor Dateien, alphabetisch ohne Beachtung der Groß-/Kleinschreibung. Die Ordner `.git` und `target` werden nicht angezeigt.

Nach dem Schließen des Editors mit `STRG + X` bleibt der Ordnerbaum stehen.

| Taste | Aktion |
|---|---|
| Pfeiltasten, `Pos1`, `Ende`, `Bild hoch`, `Bild runter` | Navigation |
| `STRG + S` | Speichern |
| `STRG + Shift + S` | Speichern unter (Pfad eingeben) |
| `STRG + X` | Editor schließen (bei Änderungen mit Rückfrage `y`/`n`) |
| `STRG + D` | Datei löschen (mit Rückfrage) |
| `STRG + L` | Zeile löschen |
| `STRG + K` | Zeile ausschneiden |
| `STRG + U` | Ausgeschnittene Zeile einfügen |
| `STRG + R` | Datei umbenennen |
| `STRG + F` | Suchen, mit Enter zum nächsten Treffer (am Ende geht es von vorn weiter) |
| `STRG + Z` | Rückgängig |
| `STRG + A` | Alles markieren |
| `STRG + C` | Kopieren |
| `STRG + V` | Einfügen aus der Zwischenablage |
| `STRG + I` | Informationen zur Datei (Pfad, Größe, Zeilen, Zeichen, Zeilenende) |
| Maus: Klicken und Ziehen | Cursor setzen und Text markieren |

## Projektstruktur

```text
.
├── Cargo.toml
├── Cargo.lock
├── build.rs                    Windows-Icon einbetten
├── README.md
├── LICENSE
├── .cargo/config.toml          Windows: statische Laufzeit
├── assets/                     Icons
├── packaging/                  Installer für Linux, Desktop-Eintrag
├── src/
│   ├── main.rs                 Fenster (eframe/egui)
│   ├── lib.rs                  execute(): Zeile ausführen
│   ├── parser.rs               Zeile zerlegen, Befehl erkennen
│   ├── state.rs                ShellState, $VAR-Ersetzung
│   ├── builtins.rs             echo, pwd, cd, export, env, help
│   ├── history.rs              Befehlsverlauf in Datei
│   ├── names.rs                Prüfung von Dateinamen
│   ├── explorer.rs             Ordnerbaum (Logik, ohne Oberfläche)
│   └── file_managment/
│       ├── mod.rs              Editor, Dialoge, Tastenliste
│       └── command.rs          Tastenbehandlung, Bearbeiten, Suche, Undo, Auswahl
└── tests/
    ├── builtins_tests.rs
    ├── parser_tests.rs
    └── explorer_tests.rs
```

## Tests

| Testdatei | Beschreibung |
|---|---|
| `parser_tests` | Testet den Parser unter anderem mit `ls -l`. |
| `builtins_tests` | Testet alle Builtins: `echo`, `pwd`, `cd`, `export`, `env` und `is_empty`. |

## License
Dieses Projekt steht unter der [Apache License 2.0](LICENSE).
