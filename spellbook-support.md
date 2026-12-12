# Spellbook supported protocols

Java Edition protocol numbers in descending order. The version names come from the `minecraft-data` package. Snapshots and pre-releases are left out.

Joinable versions are discovered from `LAYOUTS` in `spellbook` and printed at startup. Only joinable versions are advertised in the server list. Other versions show as incompatible, and their logins are refused with a message that lists the supported versions. Right now only 767 (1.21.1) is joinable.

| Protocol | Minecraft version | Support |
|---------:|-------------------|---------|
| 777 | 26.3 | Refused at login (play not translated) |
| 776 | 26.2 | Refused at login (play not translated) |
| 775 | 26.1.2 | Refused at login (play not translated) |
| 774 | 1.21.11 | Refused at login (play not translated) |
| 773 | 1.21.10 | Refused at login (play not translated) |
| 772 | 1.21.8 | Refused at login (play not translated) |
| 771 | 1.21.6 | Refused at login (play not translated) |
| 770 | 1.21.5 | Refused at login (play not translated) |
| 769 | 1.21.4 | Refused at login (play not translated) |
| 768 | 1.21.3 | Refused at login (play not translated) |
| 767 | 1.21.1 | Joinable |
| 766 | 1.20.6 | Refused at login (play not translated) |
| 765 | 1.20.4 | Refused at login (play not translated) |
| 764 | 1.20.2 | Refused at login (play not translated) |
| 763 | 1.20.1 | Refused at login (play not translated) |
| 762 | 1.19.4 | Refused at login (play not translated) |
| 761 | 1.19.3 | Refused at login (play not translated) |
| 760 | 1.19.2 | Refused at login (play not translated) |
| 759 | 1.19 | Refused at login (play not translated) |
| 758 | 1.18.2 | Refused at login (play not translated) |
| 757 | 1.18.1 | Refused at login (play not translated) |
| 756 | 1.17.1 | Refused at login (play not translated) |
| 755 | 1.17 | Refused at login (play not translated) |
| 754 | 1.16.5 | Refused at login (play not translated) |
| 753 | 1.16.3 | Refused at login (play not translated) |
| 751 | 1.16.2 | Refused at login (play not translated) |
| 736 | 1.16.1 | Refused at login (play not translated) |
| 735 | 1.16 | Refused at login (play not translated) |
| 578 | 1.15.2 | Not supported |
| 575 | 1.15.1 | Not supported |
| 573 | 1.15 | Not supported |
| 498 | 1.14.4 | Not supported |
| 490 | 1.14.3 | Not supported |
| 485 | 1.14.2 | Not supported |
| 480 | 1.14.1 | Not supported |
| 477 | 1.14 | Not supported |
| 404 | 1.13.2 | Not supported |
| 401 | 1.13.1 | Not supported |
| 393 | 1.13 | Not supported |
| 340 | 1.12.2 | Not supported |
| 338 | 1.12.1 | Not supported |
| 335 | 1.12 | Not supported |
| 316 | 1.11.2 | Not supported |
| 315 | 1.11 | Not supported |
| 210 | 1.10.2 | Not supported |
| 110 | 1.9.4 | Not supported |
| 109 | 1.9.2 | Not supported |
| 108 | 1.9.1 | Not supported |
| 107 | 1.9 | Not supported |
| 78 | 1.6.4 | Not supported |
| 74 | 1.6.2 | Not supported |
| 73 | 1.6.1 | Not supported |
| 61 | 1.5.2 | Not supported |
| 60 | 1.5.1 | Not supported |
| 51 | 1.4.7 | Not supported |
| 49 | 1.4.5 | Not supported |
| 47 | 1.8.9 | Not supported |
| 39 | 1.3.2 | Not supported |
| 29 | 1.2.5 | Not supported |
| 28 | 1.2.3 | Not supported |
| 23 | 1.1 | Not supported |
| 22 | 1.0.0 | Not supported |
| 5 | 1.7.10 | Not supported |
| 4 | 1.7.5 | Not supported |

Some releases share a protocol number. `minecraft-data` lists only one name per number here, so treat this table as a starting point and check the Minecraft Wiki protocol version page before writing a translator.

## How routing works

Client versions are grouped into layouts in `LAYOUTS` in `spellbook`. A layout is the set of fields in Login Success (properties, strict error flag, session UUID) and whether the client sends Login Acknowledged. Each layout is one jump from the native version (767), so the log shows a group as a range, for example `767 -> 735-758`.

## Adding a version

If the new version has the same login fields as a layout, extend that layout's range in `LAYOUTS` in `spellbook`. Otherwise add a new `Layout` with the fields it uses. Then update the row in this table.
