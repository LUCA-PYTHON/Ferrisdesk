# Sicherheit

## Eine Sicherheitslücke melden

Bitte melde Sicherheitslücken **nicht** als öffentliches Issue, sondern privat über [Report a vulnerability](https://github.com/LUCA-PYTHON/Ferrisdesk/security/advisories/new). Hilfreich sind:

- die Version von Ferrisdesk und dein Betriebssystem
- die Schritte, mit denen sich das Problem auslösen lässt
- was ein Angreifer damit erreichen könnte

Ferrisdesk ist ein privates Lernprojekt. Ich schaue mir jede Meldung an, kann aber keine feste Antwortzeit versprechen.

## Unterstützte Versionen

Korrekturen gibt es nur für die neueste Version von der [Release-Seite](https://github.com/LUCA-PYTHON/Ferrisdesk/releases).

## Welche Daten gespeichert werden

Alles liegt im Ordner `.ferrisdesk` in deinem Benutzerordner. Ferrisdesk schickt selbst nichts ins Internet. Programme, die du darin startest (z. B. `git`), können das natürlich tun.

**Verlauf (`history`):** Jede Eingabe steht dort im Klartext. Beginnt eine Zeile mit einem Leerzeichen, wird sie nicht gespeichert.

**Log (`logs/ferrisdesk.log`):**

| Steht im Log | Steht nicht im Log |
|---|---|
| Start und Ende, Version, Betriebssystem | deine Befehle mit ihren Argumenten |
| Fehler beim Speichern und Löschen, mit Dateiname | Inhalte von Dateien |
| Name eines Programms, das nicht starten konnte | deine Variablen |
| Abstürze | |

In Fehlermeldungen des Betriebssystems und bei Abstürzen kann ein ganzer Pfad vorkommen. Lies das Log deshalb kurz durch, bevor du es an ein Issue hängst.

Unter Linux darf nur dein eigener Benutzer den Ordner öffnen. Unter Windows gelten die Rechte deines Benutzerordners.

## Löschen

- Im Datei-Manager (Rechtsklick oder `STRG + D`) landen Dateien und Ordner im Papierkorb.
- `rm` löscht endgültig, wie in anderen Shells.

## Downloads prüfen

Das geht bei Releases nach 0.1.3. Ersetze `<datei>` durch den Namen der heruntergeladenen Datei.

**Herkunft:** Mit der [GitHub CLI](https://cli.github.com) prüfst du, ob die Datei vom Release-Workflow dieses Repositorys gebaut wurde:

```bash
gh attestation verify <datei> --repo LUCA-PYTHON/Ferrisdesk
```

**Prüfsumme:** Der Wert muss mit dem in `SHA256SUMS-Windows.txt` oder `SHA256SUMS-Linux.txt` übereinstimmen. Groß- und Kleinschreibung ist dabei egal.

```powershell
# Windows
Get-FileHash <datei> -Algorithm SHA256
```

```bash
# Linux
sha256sum <datei>
```

Die Windows-Dateien sind nicht signiert. Deshalb kann Windows beim Start trotzdem warnen.
