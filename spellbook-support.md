# Spellbook supported protocols

Java Edition protocol numbers in descending order. The version names come from the `minecraft-data` package. Snapshots and pre-releases are left out.

Spellcraft handles protocol 767 (1.21.1) natively. Spellbook translates login for every version from 735 (1.16) to 777 (26.3). Status requests work for any protocol number, since the server echoes it back.

Joining needs the configuration and play states too, which are not implemented yet. Clients before 1.20.2 (764) go straight to play after login, so they can log in but can't join a world yet.

| Protocol | Minecraft version | Support |
|---------:|-------------------|---------|
| 777 | 26.3 | Login (translated) |
| 776 | 26.2 | Login (translated) |
| 775 | 26.1.2 | Login (translated) |
| 774 | 1.21.11 | Login (translated) |
| 773 | 1.21.10 | Login (translated) |
| 772 | 1.21.8 | Login (translated) |
| 771 | 1.21.6 | Login (translated) |
| 770 | 1.21.5 | Login (translated) |
| 769 | 1.21.4 | Login (translated) |
| 768 | 1.21.3 | Login (translated) |
| 767 | 1.21.1 | Native (login) |
| 766 | 1.20.6 | Login (translated) |
| 765 | 1.20.4 | Login (translated) |
| 764 | 1.20.2 | Login (translated) |
| 763 | 1.20.1 | Login (translated) |
| 762 | 1.19.4 | Login (translated) |
| 761 | 1.19.3 | Login (translated) |
| 760 | 1.19.2 | Login (translated) |
| 759 | 1.19 | Login (translated) |
| 758 | 1.18.2 | Login (translated) |
| 757 | 1.18.1 | Login (translated) |
| 756 | 1.17.1 | Login (translated) |
| 755 | 1.17 | Login (translated) |
| 754 | 1.16.5 | Login (translated) |
| 753 | 1.16.3 | Login (translated) |
| 751 | 1.16.2 | Login (translated) |
| 736 | 1.16.1 | Login (translated) |
| 735 | 1.16 | Login (translated) |
| 578 | 1.15.2 | Status only |
| 575 | 1.15.1 | Status only |
| 573 | 1.15 | Status only |
| 498 | 1.14.4 | Status only |
| 490 | 1.14.3 | Status only |
| 485 | 1.14.2 | Status only |
| 480 | 1.14.1 | Status only |
| 477 | 1.14 | Status only |
| 404 | 1.13.2 | Status only |
| 401 | 1.13.1 | Status only |
| 393 | 1.13 | Status only |
| 340 | 1.12.2 | Status only |
| 338 | 1.12.1 | Status only |
| 335 | 1.12 | Status only |
| 316 | 1.11.2 | Status only |
| 315 | 1.11 | Status only |
| 210 | 1.10.2 | Status only |
| 110 | 1.9.4 | Status only |
| 109 | 1.9.2 | Status only |
| 108 | 1.9.1 | Status only |
| 107 | 1.9 | Status only |
| 78 | 1.6.4 | Status only |
| 74 | 1.6.2 | Status only |
| 73 | 1.6.1 | Status only |
| 61 | 1.5.2 | Status only |
| 60 | 1.5.1 | Status only |
| 51 | 1.4.7 | Status only |
| 49 | 1.4.5 | Status only |
| 47 | 1.8.9 | Status only |
| 39 | 1.3.2 | Status only |
| 29 | 1.2.5 | Status only |
| 28 | 1.2.3 | Status only |
| 23 | 1.1 | Status only |
| 22 | 1.0.0 | Status only |
| 5 | 1.7.10 | Status only |
| 4 | 1.7.5 | Status only |

Some releases share a protocol number. `minecraft-data` lists only one name per number here, so treat this table as a starting point and check the Minecraft Wiki protocol version page before writing a translator.

## How routing works

Client versions are grouped into layouts in `LAYOUTS` in `spellbook`. A layout is the set of fields in Login Success (properties, strict error flag, session UUID) and whether the client sends Login Acknowledged. Each layout is one jump from the native version (767), so the log shows a group as a range, for example `767 -> 735-758`.

## Adding a version

If the new version has the same login fields as a layout, extend that layout's range in `LAYOUTS` in `spellbook`. Otherwise add a new `Layout` with the fields it uses. Then update the row in this table.
