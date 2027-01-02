# Ferrisdesk
 
Ein Terminal, das mit **Rust** entwickelt wird. Das Projekt orientiert sich teilweise an meiner [C-Shell](https://github.com/LUCA-PYTHON/C-Shell).
 
Die Oberfläche läuft mit [eframe/egui](https://github.com/emilk/egui). Es gibt nur diese eine App, keine Terminal-Version.
 
Unten rechts sitzt **Firebu**, eine kleine Flamme, die auf das reagiert, was du tust.
 
![Firebu](assets/firebu-preview.gif)
 
## Funktionen
 
- Eigenes Fenster mit Eingabezeile direkt unter der Ausgabe, wie in einer Shell
- Eingebaute Befehle für Shell und Dateien: `echo`, `pwd`, `cd`, `export`, `env`, `ls`, `cat`, `mkdir`, `touch`, `rm`, `clear`, `help`, `exit` und mehr
- **Andere Programme starten**: Alles, was kein eigener Befehl ist, wird als Programm gestartet, z. B. `git status`, `cargo build` oder `python skript.py`. Die Ausgabe erscheint Zeile für Zeile, das Fenster bleibt bedienbar, und `STRG + C` bricht ab.
- Hilfe mit Themen: `help`, `help files`, `help rm`
- `fm [pfad]` öffnet den **Datei-Manager**: Ordnerbaum links, Texteditor daneben
- Ordner auf- und zuklappen, eine Ebene höher gehen (`..`), Dateien anlegen, umbenennen und löschen
- Editor mit Suche, Rückgängig und Wiederholen, Auswahl mit Maus und Tastatur, Kopieren und Einfügen
- Helles und dunkles Farbschema (`theme` oder `STRG + T`)
- Maskottchen Firebu mit 12 Animationen (siehe unten)
- Verlauf: Mit ↑ und ↓ blätterst du durch alte Befehle, auch nach einem Neustart
- Gelöschtes aus dem Datei-Manager landet im Papierkorb
- Alle Daten bleiben auf deinem Rechner (siehe [Deine Daten](#deine-daten))
- Läuft unter Windows und Linux (auch in WSL)
 
## Download
 
Die fertigen Dateien gibt es auf der [Release-Seite](../../releases). Es muss weder Rust noch etwas anderes installiert sein.
 
| System | Datei | Hinweis |
|---|---|---|
| Windows | `ferrisdesk_<version>_x64-setup.exe` | Installer, empfohlen |
| Windows | `ferrisdesk-<version>-windows.zip` | ohne Installation |
| Linux | `ferrisdesk_<version>_amd64.deb` | Debian, Ubuntu, Mint |
| Linux | `ferrisdesk_<version>_x86_64.AppImage` | ohne Installation |
| Linux | `ferrisdesk-<version>-linux.tar.gz` | nur das Programm |
 
Windows kann beim ersten Start warnen („Der Computer wurde durch Windows geschützt“), weil die Datei nicht signiert ist: *Weitere Informationen* → *Trotzdem ausführen*. Ist **Smart App Control** aktiv, kann Windows nicht signierte Programme ganz blockieren.
 
Ob eine Datei wirklich aus diesem Repository stammt, lässt sich bei Releases nach 0.1.3 prüfen. Wie das geht, steht in der [SECURITY.md](SECURITY.md#downloads-prüfen).
 
## Befehle
 
`help` zeigt die wichtigsten Befehle, `help <thema>` alle Befehle eines Themas (`shell`, `files`, `editor`, `app`) und `help <befehl>` die Beschreibung eines einzelnen Befehls.
 
### Shell
 
| Befehl | Beschreibung |
|---|---|
| `echo <text>` | Gibt den Text in einer neuen Zeile aus. |
| `pwd` | Zeigt den aktuellen Pfad an. |
| `cd [pfad]` | Wechselt das Arbeitsverzeichnis. Ohne Pfad geht es in den Home-Ordner. |
| `export <NAME>=<wert>` | Setzt eine Variable. Mit `$NAME` wird sie später eingesetzt. |
| `env [NAME]` | Gibt alle oder eine einzelne Variable aus. |
| `clear` oder `cls` | Leert die Ausgabe. |
| `help [thema\|befehl]` oder `h` | Zeigt die Hilfe. |
| `exit` | Beendet Ferrisdesk. |
| `ls [pfad]` | Zeigt Dateien und Ordner an. |
| `cat <datei>...` | Gibt den Inhalt einer oder mehrerer Dateien aus. |
| `mkdir <ordner>...` | Legt Ordner an. |
| `touch <datei>...` | Legt Dateien an oder setzt ihre Änderungszeit auf jetzt. |
| `rm [-r] <pfad>...` | Löscht Dateien **endgültig** (ohne Papierkorb). Ordner nur mit `-r`. |
 
### Datei-Manager und App
 
| Befehl | Beschreibung |
|---|---|
| `fm [pfad]` | Öffnet den Datei-Manager (siehe unten). |
| `theme [dark\|light\|system]` | Wechselt das Farbschema (wird gespeichert). Auch mit `STRG + T`. |
| `firebu [on\|off]` | Blendet Firebu ein oder aus (wird gespeichert). |
 
### Andere Programme
 
Alles, was kein eigener Befehl ist, startet Ferrisdesk als Programm:
 
```bash
git status
cargo build
python skript.py
```
 
- Die Ausgabe erscheint Zeile für Zeile, während das Programm läuft. Das Fenster bleibt dabei bedienbar.
- Solange es läuft, steht statt der Eingabezeile „*name* is running ...“, und Firebu denkt nach.
- `STRG + C` bricht das Programm ab. Ist in der Ausgabe Text markiert, wird stattdessen nur kopiert.
- Endet das Programm mit einem Fehler, steht der Exit-Code in der Ausgabe, z. B. `[exit code 1]`.
- Variablen aus `export` bekommt das Programm mit.
- Unter Windows sind `dir`, `copy` und `del` keine Programme, sondern in `cmd.exe` eingebaut. Dafür `cmd /C dir` schreiben.
- Programme, die während des Laufens nach einer Eingabe fragen (z. B. `python` ohne Skript), werden noch nicht unterstützt. Sie bekommen eine leere Eingabe.

## Andere Funktionen
 
### String-Verarbeitung
 
- Doppelte Anführungszeichen (`""`) halten Leerzeichen zusammen.
- `$NAME` wird durch den Wert der Variable ersetzt, wenn das **ganze Wort** damit beginnt. Unbekannte Variablen werden zu leerem Text.
- `STRG + C` in der Eingabezeile löscht die aktuelle Eingabe.
- Jede Eingabe wird im Verlauf gespeichert. Beginnt sie mit einem **Leerzeichen**, wird sie nicht gespeichert. Das ist praktisch für Passwörter und Tokens, z. B. ` export TOKEN=abc`.
 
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
- **Rechtsklick:** Neue Datei, Neuer Ordner, Umbenennen, Löschen (mit Rückfrage, landet im Papierkorb)
- **Refresh:** liest den Baum neu, aufgeklappte Ordner bleiben offen
- **Close:** blendet den Datei-Manager aus, die App ist wieder ein reines Terminal
- Die Breite der Seitenleiste lässt sich am Rand mit der Maus ziehen.
- Ordner stehen vor Dateien, alphabetisch ohne Beachtung der Groß-/Kleinschreibung. Die Ordner `.git` und `target` werden nicht angezeigt.
- Mit dem Mausrad lässt sich im Ordnerbaum und im Editor scrollen, im Editor mit 'Shift' auch seitlich.
 
+Nach dem Schließen des Editors mit `STRG + X` ist die App wieder ein reines Terminal.
 
| Taste | Aktion |
|---|---|
| Pfeiltasten, `Pos1`, `Ende`, `Bild hoch`, `Bild runter` | Navigation |
| `Shift` + Pfeiltasten | Text markieren |
| `STRG + S` | Speichern |
| `STRG + Shift + S` | Speichern unter (Pfad eingeben) |
| `STRG + X` | Editor schließen (bei Änderungen mit Rückfrage `y`/`n`) |
| `STRG + D` | Datei in den Papierkorb verschieben (mit Rückfrage) |
| `STRG + L` | Zeile löschen |
| `STRG + K` | Zeile ausschneiden |
| `STRG + U` | Ausgeschnittene Zeile einfügen |
| `STRG + R` | Datei umbenennen |
| `STRG + F` | Suchen, mit Enter zum nächsten Treffer (am Ende geht es von vorn weiter) |
| `STRG + Z` | Rückgängig |
| `STRG + Y` | Wiederholen |
| `STRG + A` | Alles markieren |
| `STRG + C` | Kopieren |
| `STRG + V` | Einfügen aus der Zwischenablage |
| `STRG + I` | Informationen zur Datei (Pfad, Größe, Zeilen, Zeichen, Zeilenende) |
| `STRG + T` | Farbschema wechseln |
| Maus: Klicken und Ziehen | Cursor setzen und Text markieren |
 
Der Editor öffnet keine Binärdateien, keine Dateien, die kein gültiges UTF-8 sind, und keine Dateien über 10 MB. Gespeichert wird erst in eine temporäre Datei, die dann die alte ersetzt. So geht bei einem Fehler nichts verloren.
 
## Firebu
 
Firebu sitzt im Terminal unten rechts. Verdeckt er Text, wird er halb durchsichtig.
 
| Animation | Wann |
|---|---|
| Winken | beim Start |
| Blinzeln | zwischendurch, wenn nichts passiert |
| Jubeln | Befehl erfolgreich, Klick auf Firebu |
| Sauer | Befehl fehlgeschlagen |
| Denken | solange ein Programm läuft (z. B. `cargo build`) |
| Schlafen | 2 Minuten ohne Eingabe, wacht bei der nächsten Taste auf |
| Tanzen | Farbschema gewechselt (`theme` oder `STRG + T`) |
| Verliebt | dreimal schnell auf Firebu klicken |
| Flammen-Boost | `firebu on` |
| Schreck | Datei oder Ordner gelöscht |
| Tschüss | `firebu off`, Firebu winkt und verglüht |
 
## Deine Daten
 
Ferrisdesk speichert alles nur auf deinem Rechner und schickt selbst nichts ins Internet. Die Dateien liegen im Ordner `.ferrisdesk` in deinem Benutzerordner:
 
| Datei | Inhalt |
|---|---|
| `history` | Verlauf deiner Eingaben (beim Start werden die neuesten 1000 geladen) |
| `theme`, `firebu` | Einstellungen |
| `logs/ferrisdesk.log` | Start, Ende, Fehler und Abstürze (höchstens 1 MB, dazu das vorherige Log als `ferrisdesk.old.log`) |
 
Du kannst den Ordner jederzeit löschen, wenn Ferrisdesk geschlossen ist. Mehr dazu steht in der [SECURITY.md](SECURITY.md).
 
## Tests
 
Alle Tests laufen mit `cargo test`.
 
| Testdatei | Beschreibung |
|---|---|
| `app_dir_tests` | Der Ordner `.ferrisdesk`: Anlegen, Schreiben, Rechte unter Linux |
| `builtin_tests` | Die Datei-Befehle `ls`, `cat`, `touch`, `rm` und `clear` |
| `command_reader_tests` | Zerlegen der Eingabe (auch mit Anführungszeichen) und Erkennen der Befehle |
| `commands_tests` | Die Builtins `cd`, `export` und `env` |
| `editor_tests` | Editor: Bearbeiten, Speichern, Suche, Undo/Redo, Datei-Prüfungen |
| `file_names_tests` | Erlaubte und verbotene Dateinamen (auch Windows-Namen wie `CON`) |
| `firebu_tests` | Firebu: Reaktionen, Blinzeln, Schlafen, Verliebt, Tschüss |
| `folder_tree_tests` | Ordnerbaum: Sortieren, Auf- und Zuklappen, Anlegen, Umbenennen, Löschen |
| `help_tests` | Hilfe: Übersicht, Themen, einzelne Befehle |
| `history_tests` | Verlauf: Laden, Blättern mit ↑/↓, doppelte, leere und geheime Zeilen |
| `logging_tests` | Log: Aufbau einer Zeile, Rotation, keine gefälschten Einträge |
| `run_line_tests` | Ganze Zeilen ausführen (`fm`, `theme` und `firebu` geben den richtigen nächsten Schritt zurück) |
| `settings_tests` | Theme und Firebu lesen, schreiben und durchwechseln |
| `variables_test` | `$NAME` ersetzen, `export` zusammen mit `echo`, unbekannte Befehle |
 
## License
Dieses Projekt steht unter der [Apache License 2.0](LICENSE).
 