# Spellbook supported protocols

Java Edition protocol numbers in descending order. The version names come from the `minecraft-data` package. Snapshots and pre-releases are left out.

Spellcraft handles protocol 767 (1.21.1) natively. Spellbook translates login for 768 through 777. Protocols 776 and 777 are translated as well. Their login layout matches 775. Their login IDs were checked against the wiki and go-mcjava's v776 and v777 packages. Status requests work for any protocol number, since the server echoes it back.

Joining needs the configuration and play states too. Those are not translated yet.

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
| 766 | 1.20.6 | Status only |
| 765 | 1.20.4 | Status only |
| 764 | 1.20.2 | Status only |
| 763 | 1.20.1 | Status only |
| 762 | 1.19.4 | Status only |
| 761 | 1.19.3 | Status only |
| 760 | 1.19.2 | Status only |
| 759 | 1.19 | Status only |
| 758 | 1.18.2 | Status only |
| 757 | 1.18.1 | Status only |
| 756 | 1.17.1 | Status only |
| 755 | 1.17 | Status only |
| 754 | 1.16.5 | Status only |
| 753 | 1.16.3 | Status only |
| 751 | 1.16.2 | Status only |
| 736 | 1.16.1 | Status only |
| 735 | 1.16 | Status only |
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

spellbook keeps a graph of translation steps, one per pair of adjacent versions, in `EDGES`. To handle a client, it finds the shortest chain of steps from the native version (767) to the client's version and applies each one in order. A version with a direct edge takes one step. A version reached only through a chain takes one step per version in between. For example, 775 has no direct edge, so it takes eight steps from 767.

## Adding a version

Add an `Edge` to `EDGES` in `spellbook` from the previous version to the new one, with a function that converts its login packets if the layout changed. Add a direct edge from 767 only if it's cheaper than the chain. Then update the row in this table.
