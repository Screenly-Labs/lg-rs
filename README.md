# lg-rs

Synchronous Rust control for LG TVs, plasma monitors, video walls and commercial signage. **Specification-based, with no hardware verification.** Pick a profile from the source index below. Model, region, input, firmware and current picture mode can all affect support.

## Serial control

```rust,no_run
# #[cfg(feature = "serial")]
# fn main() -> lg_rs::Result<()> {
use lg_rs::{Monitor, commands::led};
use std::time::Duration;

let power = led::Power::read();
let mut display = Monitor::open_for("/dev/ttyUSB0", Duration::from_secs(2), 1, &power)?;
if display.execute(power)? == led::Power::ON {
    let serial = display.execute(led::serial_number())?;
    let fans = display.execute(led::fan_speeds())?;
    println!("{serial} {fans:?}");
    display.execute(led::Volume { value: 25 }.write()?)?;
}
# Ok(())
# }
# #[cfg(not(feature = "serial"))]
# fn main() {}
```

`Monitor::new(stream, id)` accepts any blocking `Read + Write` stream. Disable the default `serial` feature for a protocol-only build. Supply finite I/O timeouts. Packet-based transports can call `Request::encode` and `Request::decode` independently. A timeout leaves state unknown. Drain or reopen the stream after framing errors before retrying.

```rust
use lg_rs::commands::{signage, tv};
let select = tv::Input { value: 0x90 }.write()?;
assert_eq!(select.encode(10)?, b"xb 0A 90\r");
assert_eq!(select.decode(10, b"b 0a OK90x")?.value, 0x90);
let grid = signage::TileMode::grid(3, 2)?.write()?;
assert_eq!(grid.encode(1)?, b"dd 01 32\r");
# Ok::<(), lg_rs::Error>(())
```

All profiles use ASCII, 8N1 and no flow control. Use the crossed cable or phone jack adapter specified for the model. The default `Monitor::open` is 9600 baud. Use `open_for` for other speeds or extended IDs. The original convenience methods cover common two-character 9600 baud commands only. They do not select a profile. Use one profile per connection.

Pass a decimal Set ID. The two-character protocol encodes it as hexadecimal. Use `Monitor::addressed` for IDs above 99 on supported models. Broadcast is excluded because acknowledgements can be absent or collide. Some early monitors use a single-letter operation and a different reply format.

**USB standby limitation.** Native RS-232C can answer `ka` in standby on supported models. A TV-side USB connection may require a separately purchased PL2303 converter. The TV may stop responding over USB in standby. Check remote wake on your model before relying on it. See [LG’s setup guide](https://www.lg.com/ca_en/support/product-support/troubleshoot/help-library/cs-CT52001643-20153058982994/) and External Control Device Setup in the model manual.

## Choosing commands

The command structs name the fields in transmission order. Their rustdoc lists the allowed wire values and source pages. Constructing a write validates the fields before any I/O. Read-only records have no write method. A successful write normally echoes the data. Some examples of differences that affect integrations follow.

- TV `ke` value 01 enables sound in the LK59 profile and mutes it on 42PX3RV and 50PC1DR. The latter use `AudioMute`.
- For `xb`, LK59 uses 90–93 for HDMI 1–4. LW47 also lists 70–73, 80–83 and A0–A3. Signage uses some of those values for DVI, OPS or PC labels. LED adds SDI F0–F9. Check the exact port table before switching.
- `dd` packs columns then rows on webOS signage. The 55WV70MS manual reverses them. `xc` uses 10 for PIP, 22/23/24 for PBP and 25 for the LED three-pane 1:2:1 variant. `mi` selects off, auto or custom with 00, 01 or 02. Use `priorities` in custom mode.
- A module’s `RECORDS` lists its locally defined fixed-field records. It excludes re-exports and variable-format helpers. The guides reviewed provide no universal model or capability query. Select the profile using inventory or the label. Where listed, `fy`, `fz` and `jx` return a serial number, software version and Set ID respectively. None identifies every supported command.
- `Error::Unsupported` represents a documented unsupported-function code on older profiles. Other NG replies preserve a code or return `NegativeAck`. NG can also mean an invalid state. Avoid probing with writes, especially resets, PIN changes and power commands.

## Network control

For US OLED B6P/C6P/E6P, LG documents a Telnet service on port **9761**. Enable Network IP Control on the TV and reboot as directed in section p.13. Disable it when unused. Supply a Telnet session that submits a line and returns the reply without line endings. The crate implements the command vocabulary and OK/NG parser. It does not open a network connection or negotiate Telnet.

```rust
use lg_rs::network::{Command, Session};
fn mute(session: &mut impl Session) -> lg_rs::Result<()> {
    Command::AudioMute(true).execute(session)
}
assert_eq!(Command::Volume(15).line()?, "VOLUME_CONTROL 15");
# Ok::<(), lg_rs::Error>(())
```

The IP guide lists power off only. It discusses Wake on LAN separately. The serial `sn 80/81/82` operations configure wired networking. No LG encryption or authentication protocol is assumed.

### webOS Signage over the network

webOS Signage displays accept the RS-232C Set-ID frames on TCP **9761** (`platform::CONTROL_PORT`), so every serial profile also works over Ethernet or Wi-Fi. `Monitor::connect` opens the connection with bounded timeouts. Pass the Set ID from the display's General menu. The service is unauthenticated. Block it with Port Control or a firewall where it is not needed.

```rust,no_run
use lg_rs::{Monitor, commands::six, platform::{CONTROL_PORT, Platform}};
use std::time::Duration;

let platform = Platform::for_model("55UH5N-E").unwrap();
assert_eq!(platform.nearest_profile(), "six");
let mut display = Monitor::connect(("192.0.2.10", CONTROL_PORT), Duration::from_secs(3), 1)?;
display.execute(six::Power { state: 0x01 }.write()?)?;
# Ok::<(), lg_rs::Error>(())
```

Path | Scope | Notes
---|---|---
TCP 9761 Set-ID frames | All webOS Signage | Power on while off requires PM Mode “Network Ready” (4.0 and later, `PmMode` / `sn 0C`). Start-up takes several seconds. `ka 02` reboots.
Wake-on-LAN | Wired port, all webOS Signage | Enable it first. Up to 3.0 it is in the installer menu, from 3.2 in General → Power or `fw`. `wol::wake` sends the magic packet.
SNMP v2c, UDP 161 | webOS Signage | Community `lgecommer`. `management::Control` lists objects `1.3.6.1.4.1.7824.300.3.1`–`.23`; GET and SET address the scalar instance, so append `.0` (`...300.3.1.0`). Values are 0–32 octets. Writing `0` to Power turns the display off. SNMP cannot turn it on again.
Port Control | 3.2 and later | Block unneeded ports. 3.2 needs firmware 04.03.10 and 4.0 needs 04.02.05. `platform::RESERVED_PORTS` lists the ports built-in services use.

`platform::Platform::for_model` maps a model name to its generation (1.0 through 24) and `profile_for_model` returns the profile written for that series or the closest generation profile. The series list is known members, not a complete catalogue. Generation 4.1 maps to `uh5f` and 6.x to `six`. Generations 22, 23 and 24 have no dedicated serial profile yet, so they also map to `six`; see the webOS Signage 6.1 and later bullet under Scope. Read values with `FF` before relying on writes there.

```rust
use lg_rs::management::Control;
assert_eq!(Control::Power.dotted(), "1.3.6.1.4.1.7824.300.3.1");
assert_eq!(Control::Power.value(Control::POWER_OFF)?, b"0");
let packet = lg_rs::wol::magic_packet(lg_rs::wol::parse_mac("a8:23:fe:01:02:03")?);
assert_eq!(packet.len(), 102);
# Ok::<(), lg_rs::Error>(())
```

## Device information and monitoring

These codecs implement the cited specifications without hardware testing. Supply a webOS TV app bridge or an SNMP receiver. For SNMP control objects see webOS Signage over the network.

Interface | Operation | Source and scope
--- | --- | ---
On-device Luna | `getSystemInfo` one-shot or subscription, model, firmware, SDK, UHD, 3D | [LG TV Device Information, getSystemInfo](https://webostv.developer.lge.com/develop/references/tv-device-information), webOS TV 1.2+, board type from 2.0
SNMP common | 1000 disconnected, 1007 offline | [SuperSign Control 1.9 p.59][trap]
SNMP player | 1 power off, 1001 CPU temperature, 1002 CPU usage, 1004 resolution, 1005 storage | [SuperSign Control 1.9 p.59][trap]
SNMP display | 25 signal, 26 board temperature, 30 fan, 32 backlight, 2001 pixel sensor, 2002 door | [SuperSign Control 1.9 p.59][trap]

[trap]: https://www.lg.com/us/business/display-solutions/supersign-w-lite/downloads/LG_SuperSign_Control_v1_9_0_Eng.pdf#page=59

Pass the parameters to `management::SERVICE` and `management::METHOD` through the app bridge. Model and firmware require user agreements. Preserve prior values for omitted keys in subscription updates. A model string alone cannot establish serial command support.

```rust
use lg_rs::management::{parameters, parse_info, Property};
let request = parameters(&[Property::Model, Property::Sdk], false)?;
assert_eq!(request["keys"][0], "modelName");
let info = parse_info(br#"{"returnValue":true,"sdkVersion":"2.0.0"}"#)?;
assert_eq!(info.model, None);
# Ok::<(), lg_rs::Error>(())
```

## Scope and unresolved documentation

- Coverage is bounded by the cited manuals. No complete LG model-to-command registry, universal LAN protocol or comprehensive list of regional firmware changes was found. `platform` maps webOS Signage series to generations and profiles, not individual commands. Projector profiles (`bx220`, `bg630`, `an110`, `dx630`, `bf60`, `au810`, `pw1000`, `bu50rg`, `bd430`, `rlja20`, `bx327`, `bx403b`, `bx501b`, `bx401c`, `dx540`, `rdjt90`, `cf3dat`, `bx286`, `bs254`, `be320`) cover only the projectors named in their cited manuals and the commands in those manuals’ RS-232C sections; other projector models and projector functions remain outside the verified source set, as do later webOS revisions, unlisted models, proprietary service operations and consumer app APIs.
- The per-command tables take precedence over summary ranges. For example webOS 3.2 lists 00–01 for power in the summary and adds 02 reboot on p.59. The 3.2 time-change examples reverse the start/end labels relative to the field table. The API uses numeric boundary selectors. The brightness schedule examples mix fd/sn/ss. The command definition and later guide use ss.
- For 3.2 the ID text says 1000 but the hex range ends at FF, so that profile stops at 255. LED specifies 3E8 explicitly. Early plasma examples show single digits and leave padding and multi-digit IDs unclear. The codec uses decimal IDs and unpadded hex data there. The M-series tile ACK shows ID 00. Some M-series individual diagrams end requests with x, conflicting with the transmission section. The codec uses CR for transmission. Both fl and fI spellings of Power Saving are exposed.
- Older M-series and plasma manuals: the M4210N, M4210C and M3202C tile tables list 00 and 12 through 44 (55 on M3202C) with the middle rows elided; the profiles accept column and row digits 1–4 (1–5) except 11. M4210N lists Set ID as decimal 1–255 on the menu and hex 0–64 on the wire, names Command 1 as k only and has no mc command although it prints IR codes. Its xb 01/06 and kb 01/07 both read RGB and the 1:1 aspect label is cut off. The M3202C summary gives ISM 00–10 and the detail lists 1, 2, 4, 8 and 10. Its fd diagram omits the space between hours and minutes while fe includes it. On M4210N, M4210C, M3202C, MW-71PY10 and RU-42PZ61, volume mute value 0 is mute on, so these profiles use `AudioEnabled`. U514A reverses it and uses `AudioMute`. MW-71PY10 shows the NG frame without data but lists NG codes. U514A prints an extra space after the data in kz, jq and jr. The split zoom tables in U514A, MW-71PY10 and RU-42PZ61 list 21, 24, 41, 42, 44, 45, 91 and 99, including “4 of 2” and “5 of 4”. The profiles accept 21–24, 41–45 and 91–99. RU-42PZ61 lists picture size 0–14 in the summary and “0 ~ 1E (or 20)” on p.41. The profile accepts 0–20. RU-42PX10 gives 0–14 in both places.
- MU-60PZ12/15 (`mu60`, owner’s manual 3828VA0277Q from archive.org, pp.50–55) uses the same single-letter frame as `plasma` at 2400 baud. The p.51 summary lists abnormal state `a` 0–1 and PIP input `e` 0–1. The detail tables on p.54 define 0–3 (OK, fan alarm, 5V down, AC down) and 0–2 (AV, component, S-AV), which are used. `j` transmits only 1 (remote control adjustment mode) and acknowledges 0 or 1, so it is split into `RemoteAdjustment` (write 1) and `AdjustmentMode` (read). The p.52 power example types an uppercase `P` while the table and frame use `p`. The codec sends `p`. MU-42PZ11/15 (`mu42`, 3828VA0296J, pp.47–52) prints the same section with `z` limited to PIP: its p.48 summary lists `z` 0–3, but the p.51 detail drops twin picture (3), so `mu42` accepts 0–2. Its `a`, `e`, `j` and `P` example discrepancies match MU-60PZ12. The MT-60PZ12/MT-60PZ14/MZ-60PZ14 manuals 3828VA0330A and 3828VA0373E print the same table on the same pages, so `mu60` covers them. They spell Colour, drop the 16:9-only DTV note under `r` and limit twin picture to Component 480p.
- Some manuals specify only “Data” for the response. The library retains ASCII serial/version and current network payloads, interprets elapsed counters as hex and handles packed hex fields for multi-byte ACKs. Confirm padding, field separators, schedule deletion replies, password echoes and downstream transfer data against the target. Lowercase x terminates a frame. Embedded x in free text is ambiguous. Reads are bounded to 4096 bytes.
- The 2007–2010 US manuals (`lc7d`, `lg60`, `lh20`, `lg90`, `lh90`, `ld420`, `lx9500`) state that the TV echoes each command and send the Set ID and data in lowercase. LC7D p.88 adds that CR LF follows the echo and the acknowledgement. These profiles skip a matching echo and leading CR LF, and never treat the x of an echoed `xb` as a terminator. The LC7D example prints a space after OK/NG and before x (`a 01 OK 01 x`), unlike its own format line, so both forms are accepted there. The TVs do not answer in standby. The 2006 `lc2d` manual documents no echo. Its `ke` data 01 mutes the sound, where LC7D and later use 01 for sound on.
- The 2006–2009 US summaries differ from their detail pages. LC7D lists `kb` 0–9 but omits 6 in the detail table. LH20 lists `ku` 00–04 but defines 00–02. The `ma` acknowledgement returns five data bytes without the attribute byte. LG60 excludes the 32–52LG60 models from its RS-232C section.
- M3800S/M2900S (`m3800`) use a separate frame, `j`, Set ID, operation letter, three decimal digits and CR, with a bare `OK`/`NG` reply and no status reads (viewer pp.24–30). The manual gives the Set ID range as 00–99 without an example. The codec sends two decimal digits. Also checked: the archive.org PDF and manualsdir M2900S-BN copies (same text), and the M3801S/M2901S manuals, which use the two-letter hex frame instead of `j`. Unlike the other manuals it specifies a straight cable. The protocol pages are labelled A1–A6 and then A11.
- RL-JA20 (`rlja20`) uses a separate frame: `k`, a group digit and a function character (`k00` power, `k3a` colour temperature G), then the Set ID and two hex data digits, each after a space, and CR (p.58). The acknowledgement starts with the two function characters only (`00 01 OK01x`), so the two-letter decoder cannot be reused. `FF` reads the status. The Set ID is 1–99, sent in hex (00–63), and 0 addresses every projector (p.58); the codec excludes broadcast. The first Power transmission diagram omits the space before the Set ID (p.59), while the read diagram and the general format include it. The codec sends the space. Volume mute 00 mutes (p.62), exposed as `AudioEnabled`. Command 1 is described as classifying factory or user adjustment mode, but only `k` is documented. The only copy found is a projector.com mirror on archive.org (`manuallib-id-2698439`) with a one-page notice before LG’s manual.
- BD430/BD450/BD460 projectors (`bd430`) use a separate text protocol with no Set ID: case-sensitive `A` or `AW` commands ending in CR, replies `-` CR (`A`) or `000` CR (`AW`), and `?` CR for NG (viewer pp.65–72). `AR1` returns the input as one digit. The p.71 hex dump of `AW SCREEN NORMAL` spells `NORML`, and the p.72 dump of `AW SCREEN 1610FULL` shows bytes 01 06 01 00 instead of ASCII digits. The codec sends the quoted command text, which matches the p.66 list. Navigation left `A3B` (2.40) appears only in the p.66 list and has no detail table. Full and Natural wide are “For BD460 only”. The declaration of conformity (p.73) adds BD470, which the RS232 section does not mention. `#!` CR cancels the one-second timeout temporarily, with no documented reply. The `AR1` table prints “RBG” and `6:[CR]`, and Lamp mode eco says “Change the input to Eco”. Only the manualsdir viewer copy was readable. Its PDF download is behind a captcha.
- ProBeam BU50RG/BU60RG/BU53RG (`bu50rg`) cites PDF pages of LG’s 2023 manual, which also covers DBU510RG. A 57-page safety booklet precedes the owner’s manual, so the printed page is the PDF page minus 57. The command reference spans PDF pp.114–137 (commands 01–95), with IR codes on pp.112–113. Detail tables override the summary: `jq` lists 00–03 but defines 01–03, and `fk` lists 00–02 but defines 00 and 02. `xu` lists 70–D3, while the detail gives 70–D2 and also 70–D3 with D3 for 13100K (Natural). The codec accepts 70–D3. `fi` has no 05. The `fd`/`fe` heading says 01–0C but the day table starts at 02. Example 2 calls `e1` a read although E1 deletes, and the `fe` read text names Timer Power On. The Auto Capture Images diagram for `sn A1` joins Data1 and Data2 without a space, so `bu50rg::auto_capture` sends them packed. `ke` 00 mutes (`AudioEnabled`), `kx` 00 turns Stop Video on (`Freeze::ON`) and `kl` 00 locks the OSD (`Osd::LOCK`). `sv` documents only 02 and 03. The `xc` notes say reads return 00 for non-external inputs; `MultiScreen` stays write-only. The `dd` note limiting tiles to “9 values of Row x Column” is ambiguous, so `dd` accepts 00–FF like the other profiles. The Set ID maximum “may differ depending on the model”. The BU50NST, BU60PST and BU53PST manuals do not use this command set; they repeat the `bf60` section (see Shared definitions).
- `webos2`, `webos3` and `sm5` state Set IDs 1 to 1000 (01H–3E8H) on pp.37 and 41 and SM5 PDF p.61. IDs above FF are sent as three hex digits (`ka 3E8 01`), as the later webOS 4.0 guides show (see the 2014–2016 bullet below). The SM5 PDF bundles the owner’s manual with a webOS guide that restarts printed numbering, so `sm5` cites PDF pages (printed page plus 33). Summary ranges lose to the detail tables: `th` lists 00–02 but details 00–03 on 3.0 p.55 and 00–01 on SM5 PDF p.73, and `sn 85` lists 00–02 but details 00–03 (2.0 p.50, 3.0 p.56). Screen Video Freeze `kx` 00 turns freezing on and 01 off (2.0 p.53, 3.0 p.59), exposed as `Freeze::ON`/`OFF`. The `tp` ACK diagrams show `x` instead of `p` (2.0 p.47, 3.0 p.52, SM5 PDF p.71), and the `sn 16` and `sn 1A` ACK diagrams place spaces around the selector. The codec expects the usual `p`, and accepts `sn` replies with the selector either packed or spaced (`OK 16 01`). The `mj` list must end in E0–E2 storage, so these profiles take `priorities(inputs, storage)`. Timer and `fu` reads assume the slot-prefixed reply used by `ws`, since the ACK diagrams list only Data1–Data3. Also checked: webOS 1.0, 3.2, 4.0, 4.0 LED, 4.1 and 6.0/6.1 guides and the 49XF3C manual, which print the same ACK without a read example.
- `fu` examples use 90, which the 2.0 and SM5 add-schedule lists omit (pp.42, PDF p.66). Only the listed values are accepted. The 3.0 guide accepts DTV or PC codes but acknowledges in PC format (p.46, “0x90 … 0xA0 is printed”), so `webos3::TimerInput` accepts only PC-format codes whose echo matches, and `webos3::timer_input_dtv` sends 90–92, 95 or 98 and expects the PC pair from Select Input (p.42), A0–A2, A5 or A8. The 3.0 Holiday Schedule `sn 1B` (p.60) shows `1a` in the transmission header and an `[s]` ACK with three data fields. The write follows the general echo rule on p.41. Reads keep the raw reply.
- 47WV50: the summary lists dd 00–01 and fk 00–02; the detail pages give dd 00–FF (rows then columns) and fk 00–03, which are used. fd/fe say “01 to 0C” but also list 00 Off, so 00–0C is accepted. The fd/fe/fu read acknowledgements show only Data1–3; reads assume the index is echoed first, as for ws, and ss reads accept either form. Later webOS guides were also checked without finding a read example. The ss example sends 70 for backlight 70, outside the 00–64 range. sv lists only data 05–07 but documents 08 and 09 replies, which are implemented. sv 07 lists 05 and 06 with the same text as 01 and 02. dn may return one or three bytes with the three unnamed. `Temperatures` names them top, bottom and main after the sibling [49XF3C/55XF3C/55XS2C owner’s manual](https://web.archive.org/web/20230628214737/https://www.lg.com/us/support/products/documents/English%28US%29.pdf) p.34: exit (top), entrance (bottom) and main board sensors, with the count varying by model. fj is 00–01 or 00–07 by model. mj accepts one to five inputs.
- 47WV30: the summary list swaps fd (On) and fe (Off), names fa as fg, and omits dh; the detail pages are used. fx minute and second are documented as 01–3B for 00–59; the codec follows 01–3B. dz is shown sent as di; jm acknowledges as z. The supported-input tables (p.67, 68, 73) vary by sub-model.
- 42/47/55WS10: the summary gives kc 01–1F, dy 00–05 and jp 01–08 while the details list discrete values, which are used. mj transmits four priorities but the acknowledgement shows three, so `ws10::priorities` returns the echoed list. The dd table labels 55 as 1×2; columns and rows 1–5 are accepted as in M4224. jo says 0–25 for 00–FE.
- 47VL10: the menu allows Set ID 1–225 but the protocol allows 01H–63H; the codec stops at 99. The summary gives kb 02–09, kc 01–09, jp 00–10, while the details list 2/7/8/9, 1/2/4–7/9 and 1/2/4/8/10. ka reads may return 9 (DPM), exposed as `PowerStatus`. Several detail diagrams (dg–dy, dw–dv) end the transmission with x instead of CR; the codec uses CR.
- webOS Signage 6.1 and later. The [43–86UL3Q/UL5Q owner's manual](https://www.adorama.com/col/productManuals/LG65UL3QE.pdf) (webOS 6.0/6.1, pp.91–95) lists the same 129 commands as `six`. Its Select Input table omits AV (20) and keeps SI App E8 and SDI F0/F2–F9. The [55EW5P-M owner's manual](https://www.manualslib.com/manual/3640391/Lg-55ew5p-M.html?page=97) (webOS Signage 23, viewer pp.97–101, printed pp.81–85) lists 127 commands in the `six` order, without Apply to all inputs (`sn 52`) and the HDMI4 Input Manager. Only that list was compared, not the detail ranges. No public command table was found for webOS Signage 22 (CPAD) or 24 (UH5Q, UH7Q, UP5Q, UP5R). The public UH5Q/UH7Q manual ([etilize copy](https://content.etilize.com/User-Manual/1086756594.pdf)) is a 20-page safety booklet that leaves external control to the full manual, and the lg.com support pages that list the full manual refused automated download. Treat `six` as unverified on those models.
- Check the model’s supported tile dimensions, number of fail-over inputs, calendar constraints, tuning region and available keys. A valid field encoding cannot establish those runtime limits. Some models implement only a subset of FF queries. No automatic fallback writes are attempted.
- 2014–2016 monitor signage (`ls75`, `se3`, `lv35`). The 42/49/55SH7DB manual repeats the SE3 command reference and IR table verbatim on PDF pp.54–70, so `se3` covers it; its pages are fourteen lower. SE3, SH7DB and LV35A allow Set IDs 1–255 (01H–FFH) or 1–1000 (001H–3E8H) on unnamed models. These profiles accept up to 1000 and send two hex digits up to FF and three above, with no zero padding despite the `001H` notation, as shown by the 1 and 1000 examples `x 01 OK31x` and `x 3e8 OK31303030x` in the [webOS 4.0 monitor guide](https://inquirecontent2.ingrammicro.com/User-Manual/1071137252.pdf) p.92 and webOS 4.0 LED p.86. The [UR567H guide 206-4384](https://www.lg.com/us/business/download/resources/CT00001837/206-4384_UR567H_Comm_Mode_Setup_Rev_D%5B20250225_224131%5D.pdf) p.93 also states that the Set ID “may be either two or three digits”, with 3E8 sent as 33 45 38. SE3/SH7DB Clock 1 lists Data1 “00 to 14: Year 2010 to 2040”, but 14H is 2030, so only 00–14 is accepted. LV35A gives a consistent 00–1E for 2010–2040. LS75A gives 04–1B for 2014–2037 on the same 2010 base. The Clock 2 notes in SE3, SH7DB and LV35A say to read it with `fa`. The codec reads `fx FF`. The summary lists give `mn` 00–01 (SE3, SH7DB, LV35A) and `dd` 00–01 (LV35A). The detail tables give 00–03 and 00–FF, and the codec uses those. LS75A packs `dd`/`dz` columns first. SE3, SH7DB and LV35A pack rows first. `TileMode::grid` follows each manual. The timer acknowledgement lists only Data1–Data3, so timer reads follow the LED repeat/hour/minute layout and reject index echoes. `fu` reads return the two undefined bytes raw. Also checked: webOS 1.0, 3.2, 4.0, 4.1 and 6.0/6.1 guides and the 49XF3C manual, which print the same ACKs without a read example. SE3, SH7DB and LV35A also show a three-byte `dn` reply without naming the bytes. `Temperatures` decodes them as top, bottom and main, following the 49XF3C/55XF3C/55XS2C manual p.34. The LS75A `mj` diagram shows Data1–Data5 with an embedded Cr, while its table defines four priorities. The codec sends four. The LS75A `tp` acknowledgement prints `x` in place of `p`. The codec expects `p`. The LS75A `fg` and `mn` descriptions swap “automatic standby” and “automatic off”. The record names follow the titles. The 1/a/A key is 53 in SE3 and SH7DB but 32 in LS75A and LV35A.
- Projectors (`bx220`, `an110`, `dx630`, `bg630`, `bf60`, `au810`, `pw1000`). BX220-JD acknowledges the `kb` RGB-DTV (06) and DVI-DTV (08) inputs as RGB-PC (07) and DVI-PC (09), and the `xb` 50 and 70 inputs as 60 and 80 (pp.28, 30). The records accept only the codes that are echoed unchanged. `bx220::input_rgb_dtv`, `input_dvi_dtv`, `external_input_rgb_dtv` and `external_input_dvi_dtv` send the DTV codes and expect the PC code in the ACK. AN110B-JD lists the same DTV codes in both the transmission and ACK columns (pp.38, 40), so they are plain values there. BX220-JD does not say whether the Set ID is sent in hexadecimal. AN110B-JD (p.37), BG630 (p.58) and BF50NST/BF60PST (section p.9) say it is, and the codec sends hexadecimal for all five. The DX630-JD summary leaves the `ju` data blank (p.33) and the detail gives 01 (p.36). Its `mc` ACK diagram shows `[b]` (p.36). The codec expects `c`. The BG630 `kd` transmission diagram omits the space between Set ID and data (p.60). The codec sends the space shown in the general format on p.58. BG630 `ka` reads only return 01 because the projector answers only when on (p.60), and its `ke` 00 turns mute on, so the record is `AudioEnabled`. BG630 and BF50NST/BF60PST list only NG data 00. BF50NST/BF60PST `ke` 00 also turns mute on (section p.13). The equalizer bit table labels 10100 as step 21 decimal (section p.17). The codec follows the bits and accepts steps 0–20, as in `tv`. That manual says `ka` works in standby only over the RS-232C cable, not over a USB-to-serial converter (section p.8). The AU810PB/HU810PW section (`au810`) repeats the BF50NST/BF60PST text with these changes: `kc` 01, 02, 04 (Vertical Zoom), 05 (4-Way Zoom) and 06 (p.12); a new `kn` Iris Mode 00–02 (p.16); `xu` 00–02 with 00 Warm and 02 Cool, the reverse of `bf60` where 00 is Cool (p.16); `xb` 92 is HDMI 3 (p.18); and the key codes drop 4D and 52 and add 0E, 42, 45 and BB (pp.2–3). The same `ke`, NG 00 and equalizer step 21 label notes apply (pp.10, 13, 17). PDF page 18 lists the RS-232C cable as an optional extra for the AU810PB only, while the section addresses both models; the earlier HU810PW/AU810PB revision SAC37813584 (2012-REV00) has no External Control Device Setup section. The PW1500G/PW1000G manual (`pw1000`) names Command 1 as j, k, m or x (p.111) but uses `np` for Energy Saving (p.119). Its `ke` 00 turns mute on (p.114), so the record is `AudioEnabled`; `ku` 03 is “not used” (p.118); the equalizer table has the same step 21 label (p.118). The `xt` transmission diagram has no trailing Cr and the `xv` diagram puts a space before Cr (pp.120–121); the codec sends the general format from p.111. `xt` Data 01 and 02 are “don’t care” when Data 00 is 01 or 02, and the codec still sends all three bytes. Its NG ACK carries only Data 00. A [PW1500/PW1000 edition](https://www.laptopsdirect.co.uk/PDFs/PW1500G.AEK_2_3441538_Original.pdf?v=4) adds tuner commands `ma` and `mb` and DTV, CADTV, CATV and ATV inputs to `xb` (pp.122, 131–134); `pw1000` follows the PW1500G/PW1000G edition only.
- Projectors (`bx327`, `bx403b`, `bx501b`, `bx401c`, `dx540`, `rdjt90`, `cf3dat`). The BX327 summary lists `ku` 0–3 (p.32) and the detail gives 0, 1, 2 and 4 (p.35); BX403B/BX503 does the same (pp.33, 35). The codec follows the details. The BX403B/BX503 manual leaves Korean text in the summary header and the `ku` note and calls `np` Lamp Mode while its data reads Low Power Off/On; its key table prints 25 codes for 23 button labels (p.36), and the codec accepts every printed code. A separate [BX503B/BX403B edition](https://www.projectisle.com.au/Images/Products/27670/lg_bx503b_manual.pdf) has the same commands and ranges on pp.32–36 but lists 22 key codes, without Timer (26), White Peaking (69) and Gamma (6E), so `bx403b` also covers BX503B. The BX501B, BX401C (p.36) and DX540 (p.34) `mc` ACK diagrams show `[b]`. The codec expects `c`. DX540 lists both `kb` and `xb` input selection (pp.31–34). RD-JT90 has no key command, uses `ke` 01 for mute on (`AudioMute`), and acknowledges RGB-DTV and DVI-DTV as RGB-PC and DVI-PC like BX220-JD (pp.28, 30); `rdjt90::input_rgb_dtv` and the related functions cover those writes. The CF3DAT `ke` transmission diagram omits the space between Set ID and data (p.45). The codec sends the space shown in the general format on p.43. CF3DAT `ke` 00 turns mute on (`AudioEnabled`).
- BX286 (`bx286`) uses a separate text protocol: `~`, a two-digit projector ID (00 for all), the decimal command number, a space, the data and CR, answered by `P` or `F` with no documented terminator (PDF pp.55–56, viewer pp.54–55). The header allows IDs 01–99 while the menu allows 0–99 (viewer p.30). The cc3 and cc4 rows repeat the cc1 and cc2 hex bytes; the codec sends the ASCII digits. The 30-minute Auto Power Off row prints `~XX1061` without the space its hex shows; the codec sends the space. Volume is 0–20 but its upper example prints the bytes for 10. Off values accept 0 or 2 “for backward compatible”; the codec sends 0. The information reply names sources VGA1/VGA2, the web information RGB1/RGB2. `~XX150 2` and the LAN module `Q01`/`S01`/`S02` commands are not implemented.
- BS254/BX254/BX324 and BS274/BX274/BX324 (`bs254`) use another text protocol with no Set ID: `~`, a command code, optional ASCII data and CR (BS254 PDF pp.52–56, printed pp.46–50; LG-hosted BS274 PDF pp.53–57, printed pp.47–51). Neither manual’s text names LG; the BS274 copy is served by LG’s download site, and Projector Central also serves the BS254 file for BS275 and BX275, which it does not name. The BS274 revision drops the S-Video command `~SS` and S-Video from the input query. The manuals say the projector “may send a return code” but define none for operation, remote or set commands, so those are encode-only, and no query response terminator is given. Input can be selected as RGB, Video or S-Video only, while the input query may return Component. The data ranges “may be different for different models” (BS254 p.55).
- BE320-SD (`be320`) uses the BX286 frame with its own command set (PDF pp.47–49, printed pp.46–48). The PDF text layer drops digits, so the tables were read from the rendered pages. The Language rows 11–20 print hex data one higher than the ASCII column (20 as 32 32), Logo off `~XX82 0` prints the hex for 3, and Lamp Life Reminder off prints `~XX109 ~0`; the codec sends the ASCII digits. Eco Mode uses 0 for on and 1 for off. Saturation is `~XX45` and Hue `~XX44`. The lamp-hour reads print four digits for Normal and five for Eco and Operating Hours, all described as `bbbb`. Read replies have no documented terminator, so `be320::Query::decode` takes a complete reply.

## Testing

Run `cargo test --locked --all-features` and `cargo test --locked --no-default-features`. The record tables in `src/commands` pair each type with a source page and fixture. `tests/manuals.rs` exercises additional manual examples through a fake duplex stream. The network tests use a fake line session. `tests/tcp.rs` runs Set-ID frames over a local TCP listener.

## Coverage and manual index

Each serial table cell names a profile and manual page. Page numbers use the printed manual or section numbering unless marked PDF. Entries describe documented operations, subject to LG’s model restrictions. Shared commands in derivative profiles are listed under their base profile.

Profile | Source and family | Baud
---|---|---:
`plasma` | [LG Plasma Monitor owner’s manual 3828VA0305D, MZ-42PZ13/17 and MT-42PZ15/17](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000031656.pdf) | 2400
`mu42` | [LG Plasma Monitor owner’s manual 3828VA0296J, MU-42PZ11/A/B/G/K/S and MU-42PZ15/A/B/G/K/S](https://archive.org/download/manualsbase-id-87481/87481.pdf) | 2400
`mu60` | [LG Plasma Monitor owner’s manual 3828VA0277Q, MU-60PZ12/A/B/K/S and MU-60PZ15/A/B/K/S](https://archive.org/download/manualzilla-id-7251734/7251734.pdf) | 2400
`mu60` | [LG Plasma Monitor owner’s manual 3828VA0277Q, MU-60PZ12/A/B/K/S and MU-60PZ15/A/B/K/S](https://archive.org/download/manualzilla-id-7251734/7251734.pdf), also [3828VA0330A, MT-60PZ12, MT-60PZ14, MZ-60PZ14](https://archive.org/download/manualzilla-id-7251753/7251753.pdf) and [3828VA0373E, MT-60PZ12V, MT-60PZ14V, MZ-60PZ14V](https://archive.org/download/manualzilla-id-7274559/7274559.pdf) | 2400
`early_tv` | [LG Plasma Monitor MT-42PZ40/41 owner’s manual](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000030497.pdf) | 115200
`px` | [LG Plasma TV 42PX3RV/42PX4RV owner’s manual](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000106656.pdf) | 9600
`pm1m` | [LG plasma monitor U514A, 42PM1M/42PM3MV/50PM1M (PDF pages)](https://archive.org/download/manualsonline-id-c62de028-3e27-41dd-9e30-ad8018517b9e/c62de028-3e27-41dd-9e30-ad8018517b9e.pdf) | 9600
`mw71` | [LG MW-71PY10/MW-71PY10G plasma monitor owner’s manual](https://archive.org/download/manualzilla-id-7013847/7013847.pdf) | 9600
`pz61` | [LG plasma TV RU-42PZ61/71, RU-50PZ61, RU-60PZ61](https://archive.org/download/manualsonline-id-81732a33-b912-4fab-8915-3990f7a5f373/81732a33-b912-4fab-8915-3990f7a5f373.pdf) | 9600
`px10` | [LG plasma TV RU-42PX10/11/20, RU-50PX10/11/20](https://archive.org/download/manualsonline-id-3f0f729b-5ed6-48b8-b090-8d3d08179c96/3f0f729b-5ed6-48b8-b090-8d3d08179c96.pdf) | 9600
`dvr` | [LG 50PC1DR/50PC1DRA owner’s manual 38289U0512E Rev D (PDF pages)](https://www.lg.com/us/support/products/documents/38289U0512Een_RevD.pdf) | 9600
`lc2d` | [LG owner’s manual 38289U0527B (0603-REV03), 32/37/42LC2D, 42PC3D, 42PC1DVH, 50PC3D (US 2006)](https://web.archive.org/web/20211018073631/https://www.lg.com/us/support/products/documents/37LC2D.pdf) | 9600
`lc7d` | [LG owner’s manual 32/37/42LC7D, 42/50PC5D (US 2007, printed pages)](https://web.archive.org/web/20240704002051/https://www.lg.com/us/support/products/documents/eng.pdf) | 9600
`lg60` | [LG owner’s manual SAC30708020 (0803-REV04), 32–52LG30/50/70, 42/50PG25, 50/60PG60 (US 2008)](https://lg.com/us/tv-audio-video/pdf/LG60_manual.pdf) | 9600
`lg90` | [LG TV Owner’s Manual 47LG90 SAC30708020 REV08](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000186621.pdf), PDF pp.130–137 | 9600
`lh90` | [LG TV Owner’s Manual 42/47/55LH90 SAC33601906 REV01](https://gscs-b2c.lge.com/open/downloadFile?fileId=Dio7Cl0KD5l47iemTjYVw), PDF pp.113–119 | 9600
`ld420` | [LG TV Owner’s Manual LD420/450/520 and LE5300/5500/7300 SAC34134204 REV10](https://gscs-b2c.lge.com/open/downloadFile?fileId=3gfIuS1NhqbKwin9emVw), PDF pp.151–157 | 9600
`lx6500` | [US LG Owner’s Manual SAC34134203, LD550/650, LE5350/5400/5500/7500/8500 and LX6500](https://gscs-b2c.lge.com/open/downloadFile?fileId=lCrXkrrQDYpdxMYBbnQmQ), PDF pp.183–189, LCD models only | 9600
`lx9500` | [LG TV Owner’s Manual LX9500 SAC34134205](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000255747.pdf), PDF pp.181–187 | 9600
`lh20` | [LG owner’s manual SAC33601901 (0901-REV01), 19–42LH20, 32–47LH30, 19–26LU55 (US 2009)](https://images10.newegg.com/User-Manual/User_Manual_89-005-079.pdf) | 9600
`lb` | [LG LCD/Plasma owner’s manual 42LB7RF/47LY3RF/60PY3RF series](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000174712.pdf) | 9600
`lk` | [LG LK45/PZ25/PW45 owner’s manual](https://gscs-b2c.lge.com/open/downloadFile?fileId=UufR5pRBoJQSjFsMziZHg) | 9600
`lw` | [LG LED LCD/LCD/Plasma LW47/LV37/PZ75 family owner’s manual](https://gscs-b2c.lge.com/open/downloadFile?fileId=m4BIcM83vFkm2M3XsLTGrw) | 9600
`ln` | [LG LN5700/5710/5750/5790 MFL67690903 (2013), External Control Device Setup](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000531526.pdf) | 9600
`tv` | [LG LK59/LK61/LK62 MFL70380002, External Control Device Setup (section pages)](https://gscs-b2c.lge.com/open/downloadFile?fileId=JinguFbudRE6ET9fbc8OsQ) | 9600
`commercial_tv` | [LG LED TV MFL71697902 (2022 revision)](https://gscs-b2c.lge.com/open/downloadFile?fileId=VGVzPw9pazQvO2H6NCtIA) | 9600
`oled` | [LG OLED TV Safety and Reference MFL72107202 (2024)](https://gscs-b2c.lge.com/open/downloadFile?fileId=nzKZU7xsxNxjHyQj5WjA) | 9600
`m3800` | [LG M3800S/M2900S owner’s manual (viewer pages)](https://www.manualsdir.com/manuals/162890/lg-m3800s-m2900s.html?page=24), separate `j`-frame codec | 9600
`rlja20` | [LG RL-JA20 LCD projector owner’s manual (printed pages; PDF page is one higher)](https://archive.org/download/manuallib-id-2698439/2698439.pdf), separate `k`-group codec | 19200
`m4210n` | [LG M4210N-B21 user’s guide (PDF pages)](https://archive.org/download/manualzilla-id-7229449/7229449.pdf) | 9600
`m4210c` | [LG M4210C-BA owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/387010/lg-m4210c-ba.html?page=42) | 9600
`m4212c` | [LG M3202C/M3702C/M4212C owner’s manual 3840TRL098E (manualsdir viewer pages)](https://www.manualsdir.com/manuals/386628/lg-m3202c-ba.html?page=41) | 9600
`m4224` | [LG Monitor Signage M4224C/F owner’s manual (PDF pages)](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000336852.pdf) | 9600
`m3204` | [LG Monitor Signage M3204C/M4716C owner’s manual (PDF pages)](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000347266.pdf) | 9600
`m4214` | [LG Monitor Signage M4214C owner’s manual (PDF pages)](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000266292.pdf) | 9600
`wv` | [LG Monitor Signage 55WV70MS owner’s manual](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000384475.pdf) | 9600
`ws` | [LG Monitor Signage 84WS70MS owner’s manual](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000473659.pdf) | 9600
`lv35` | [LG Monitor Signage 47LV35A/55LV35A owner’s manual (2014)](https://archive.org/download/manualsonline-id-20a5711c-0b77-44d9-8444-06c26f5dfe13/20a5711c-0b77-44d9-8444-06c26f5dfe13.pdf) | 9600
`ls75` | [LG Monitor Signage 42/49/55LS75A owner’s manual (PDF pages)](https://archive.org/download/manualsonline-id-e14f5ee1-f4fb-4e49-82c2-4ae8e23a6c1d/e14f5ee1-f4fb-4e49-82c2-4ae8e23a6c1d.pdf) | 9600
`se3` | [LG Monitor Signage 32–65SE3B/SE3KB and 43–55SL5B owner’s manual (PDF pages)](https://www.appliancesdirect.co.uk/PDFs/55SE3KB_UserManual1.PDF), also [42/49/55SH7DB (2016)](https://archive.org/download/manualsonline-id-46c801fb-1336-4b2f-b009-c45c5b255ace/46c801fb-1336-4b2f-b009-c45c5b255ace.pdf) | 9600
`wv50` | [LG Monitor Signage 47WV50BR/MS/BS owner’s manual (2012–13)](https://archive.org/download/manualsonline-id-bd93b832-641e-4ac7-bc5e-0d0cffd92b9d/bd93b832-641e-4ac7-bc5e-0d0cffd92b9d.pdf) | 9600
`wv30` | [LG Monitor Signage 47WV30MS/BR/BS owner’s manual (2010–11)](https://archive.org/download/manualsonline-id-cef7f218-0b1e-4da0-87cb-d157647a2db4/cef7f218-0b1e-4da0-87cb-d157647a2db4.pdf) | 9600
`ws10` | [LG Monitor Signage 42/47/55WS10 owner’s manual (2010)](https://archive.org/download/manualsonline-id-fafefd8c-df00-4907-80eb-82719a4d9f83/fafefd8c-df00-4907-80eb-82719a4d9f83.pdf) | 9600
`vl10` | [LG Monitor Signage 47VL10 owner’s manual (2009–10)](https://archive.org/download/manualsonline-id-055497d2-c2bb-47e1-bf37-dbbcb5c339a8/055497d2-c2bb-47e1-bf37-dbbcb5c339a8.pdf) | 9600
`signage` | [LG Digital Signage webOS 3.2 User Guide](https://cdn.cs.1worldsync.com/2a/aa/2aaad4fc-bb6d-4ce3-8c0b-1a5a3db9e6d9.pdf) | 9600
`signage_update` | [LG webOS 3.2 User Guide (97 commands)](https://gscs-b2c.lge.com/open/downloadFile?fileId=51uORuSxp1z0pmvCC5ywcw) | 9600
`led` | [LG Digital Signage webOS 4.0 LED User Guide](https://gscs-b2c.lge.com/open/downloadFile?fileId=PcuG2cVR9vN8jNAAwyBmrg) | 9600
`uh` | [LG 65UH5J-H User Guide](https://www.manualowl.com/m/LG/65UH5J-H/Manual/700429) | 9600
`uh5f` | [LG Digital Signage webOS 4.1 owner's manual, 43–65UH5F/UH7F and 43–65UM3F/UM3DF](https://cdn.cs.1worldsync.com/1b/ee/1beec5bd-9529-4663-a22e-1e270cfd072a.pdf) | 9600
`webos2` | [LG Digital Signage webOS 2.0 User Guide](https://inquirecontent2.ingrammicro.com/User-Manual/1059826937.pdf) | 9600
`webos3` | [LG Digital Signage webOS 3.0 User Guide, 43SM5C](https://www.laptopsdirect.co.uk/PDFs/43SM5C_1_Original.pdf?v=3) | 9600
`sm5` | [LG Monitor Signage 32–65SM5B/SM5KB and 43–55SM3B owner’s manual (PDF pages)](https://www.laptopsdirect.co.uk/PDFs/55SM5KB_UserManual1.PDF?v=1) | 9600
`bu50rg` | [LG ProBeam BU50RG/BU60RG/DBU510RG/BU53RG DLP projector owner’s manual (2023, PDF pages)](https://www.projectorcentral.com/pdf/projector_manual_12347.pdf), also [BU70QGA (manualsdir viewer pages)](https://www.manualsdir.com/manuals/859085/lg-probeam-bu70qga-7000-lumen-4k-laser-smprojector.html?page=114) | 9600
`bd430` | [LG BD430/BD450/BD460 projector owner’s manual 4100411501 Rev. B (manualsdir viewer pages)](https://www.manualsdir.com/manuals/387231/lg-bd430-bd460-bd450.html?page=65), separate text codec without Set ID | 19200
`bx220` | [LG BX220-JD projector owner’s manual](https://www.projectisle.com.au/Images/Products/3404/lg_bx220_manual.pdf), also in the [manualsdir viewer](https://www.manualsdir.com/manuals/166714/lg-bx220-jd.html?page=26) | 115200
`an110` | [LG AN110B-JD/AN110W-JD projector owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/166112/lg-an110b-jd-an110w-jd.html?page=36) | 115200
`dx630` | [LG DX630-JD projector owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/387685/lg-dx630-jd.html?page=32) | 9600
`bg630` | [LG BG630/BG650 projector owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/387514/lg-bg630.html?page=57) | 9600
`bf60` | [LG ProBeam BF50NST/BF60PST owner’s manual (2021), External Control Device Setup (section pages)](https://www.lg.com/us/business/download/resources/CT40000311/BF50NST_BF60PST_ENG_US%5B20210819_232855%5D.pdf), also [BU50NST/GRU510N/BU60PST](https://www.lg.com/us/business/download/resources/CT40000311/BU50NST_BU60PST_ENG_US%5B20210819_233031%5D.pdf) and [BU53PST](https://gscs-b2c.lge.com/open/downloadFile?fileId=kHwYKGUPz7sBRFD5UcKwyQ) | 9600
`au810` | [LG AU810PB/HU810PW DLP projector owner’s manual SAC37813585 (2503-REV04), External Control Device Setup SAC37813587 (section pages)](https://gscs-b2c.lge.com/open/downloadFile?fileId=HLB6VkxsMdoGdKzgjPid2Q) | 9600
`pw1000` | [LG MiniBeam PW1500G/PW1000G DLP projector owner’s manual SAC37034629 (1803-REV03)](https://gscs-b2c.lge.com/open/downloadFile?fileId=3OtJSxVKEl1NRWYplgsZw) | 9600
`bx327` | [LG BX327 DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_6082.pdf) | 9600
`bx403b` | [LG BX403B/BX503 DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_6190.pdf) | 9600
`bx501b` | [LG BX501B DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_5401.pdf) | 9600
`bx401c` | [LG BX401C DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_5402.pdf) | 9600
`dx540` | [LG DX540 DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_4199.pdf) | 9600
`rdjt90` | [LG RD-JT90 DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_3174.pdf) | 115200
`cf3dat` | [LG CF3DAT LCOS projector owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/388008/lg-cf3dat.html?page=43) | 9600
`bx286` | [LG BX286-SD RS232 Command Table, BX286 owner’s manual appendix (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_6391.pdf), also in the [manualsdir viewer](https://www.manualsdir.com/manuals/387383/lg-bx286.html?page=54), separate `~` text codec | 9600
`bs254` | [BS254/BX254/BX324 DLP projector user’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_5653.pdf) and [LG BS274/BX274/BX324 manual (LG download)](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000336570.pdf), separate `~` text codec without Set ID | 9600
`be320` | [LG BE320-SD DLP projector owner’s manual P/N SAC30190915 Rev. A (archive.org PDF)](https://archive.org/download/manualzilla-id-7206291/7206291.pdf), separate `~` text codec | 9600

### Shared definitions

- `lk` shares the LW picture, audio and 3D definitions (LK pp.111–116). `ln` shares the controls re-exported from `tv` (LN section pp.5–11), with power off only and a narrower input list. [UJ65 MFL69668902](https://gscs-b2c.lge.com/open/downloadFile?fileId=fW27x1awNaIPdlWwsXYQ) also lists the LK59-style command set in section pp.5–12.
- `commercial_tv` shares the common OLED controls (LED pp.26–33). [UM7/UM6 installation manual MFL72005101](https://gscs-b2c.lge.com/open/downloadFile?fileId=yiyeOq4jHwZJBJ4arXbgA) pp.67–73 also lists these codes, including internal playback. IR keys are model-specific.
- `bu50rg` also covers the ProBeam BU70QGA. Its [owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/859085/lg-probeam-bu70qga-7000-lumen-4k-laser-smprojector.html?page=114) repeats the BU50RG RS-232C section, with every command, value and range unchanged: IR codes viewer pp.110–111, 9600 bps on p.113, Set ID 1–1000 on pp.112 and 118, summary pp.114–117 and commands 01–95 on pp.119–135. Its viewer pages are two lower than the `bu50rg` PDF pages, so the same inconsistencies apply. The only textual difference is labelling: Picture Mode `dx` 04 and HDR Picture Mode `sn C4` 04 read “Education” without “Screen Game” (pp.119, 135); the codes are unchanged.
- `bf60` also covers the ProBeam BU50NST, GRU510N, BU60PST, DBU510P, BU60PSM and BU53PST, and the DBF510P listed in the [2023 BF50NST revision](https://gscs-b2c.lge.com/open/downloadFile?fileId=KdgTj7xwyltFGTq3aAlftA). The External Control Device Setup sections of the [BU50NST/GRU510N/BU60PST manual](https://www.lg.com/us/business/download/resources/CT40000311/BU50NST_BU60PST_ENG_US%5B20210819_233031%5D.pdf), its [2023 revision](https://gscs-b2c.lge.com/open/downloadFile?fileId=jGGxy2rENMrlIFsvz4ZkWA) and the [BU53PST manual](https://gscs-b2c.lge.com/open/downloadFile?fileId=kHwYKGUPz7sBRFD5UcKwyQ) match the BF50NST/BF60PST text word for word on the same PDF pages (section pp.2–18, PDF pp.135–151), so the same section pages and inconsistencies apply. The European BU50NST/GRU510N edition (P/NO SAC37813566, section P/NO SAC37813568) differs only in spelling “Colour”. These are 4K models; they do not use the `bu50rg` command set.
- `uh5f` shares the LED operations. Its 111-command list (pp.58–62) and detail pages (pp.63–88) match the webOS 4.0 LED guide except Select Input without SDI F0–F9 (p.64), DPM without 02 (p.71) and ISM without 02 (p.73), and it has no Quiet Mode `sn C7`. Its IR key table (pp.54–55) matches `led`.
- `signage_update` shares the webOS 3.2 commands (updated pp.55–80). `uh` shares the LED operations (UH pp.86–115) with separate inputs, language, screen sharing, timer capacity and Quick Start+. Re-exported features remain conditional on model support.
- `px10` shares the `pz61` definitions (RU-42PX10 pp.34–38, keys p.40) and narrows the Double Window picture size. The [RU-42PX10C manual](https://archive.org/download/manualsonline-id-6525667d-7d0d-4b40-82e1-da991ebf5cd9/6525667d-7d0d-4b40-82e1-da991ebf5cd9.pdf) prints the same table. The [M3701C-BA manual](https://www.manualsdir.com/manuals/387530/lg-m3701c-ba.html?page=44) (viewer pp.44–60) repeats the `m4210c` section without ISM value 3. The [M4210N manual](https://archive.org/download/manualzilla-id-7238200/7238200.pdf) revision without the Temperature and xb commands uses input 0–1 and aspect 0–1; `m4210n` follows the later revision.
- IR key tables appear in LC2D p.61, LC7D p.85, LG60 p.128, LH20 p.109, PX p.43, DVR PDF p.140, LB pp.94–95, LK p.109, LW p.145, LN and LK59 section p.2, LED TV pp.22–23, OLED p.26, M4224 PDF p.75, M3204 PDF pp.89–90, M4214 PDF pp.86–87, M4210C viewer p.58, M3202C viewer p.67, MW-71PY10 p.38, U514A p.40, RU-42PZ61 p.43, WV p.63, WS p.53, WV50 p.65, WV30 p.79, WS10 p.67, VL10 p.47, signage pp.50–51, LED signage pp.57–58, webOS 2.0 pp.30–31, webOS 3.0 pp.34–35, SM5 PDF pp.56–57, LS75A PDF pp.55–56, SE3 PDF pp.68–69, LV35A p.52, BU50RG PDF pp.112–113, BU70QGA viewer pp.110–111, DX630-JD p.36, BG630 p.65, BF50NST/BF60PST section pp.2–3, AU810PB/HU810PW section pp.2–3 and PW1500G/PW1000G pp.106–107.BX327 p.36, BX403B/BX503 p.36, BX501B p.36, BX401C p.36, DX540 p.34 and CF3DAT p.48.

### Serial command reference

Code | Operation | Profile and source page
---|---|---
`a` | Abnormal | mu60 54, mu42 51
`a` | FanAlarm | plasma 48
`b` | Brightness | plasma 48, mu60 53, mu42 50
`c` | Color | plasma 48, mu60 53, mu42 50
`d` | Osd | plasma 48, mu60 54, mu42 51
`dd` | TileMode | m4224 43, m3204 59, m4214 56, wv 74, signage 64, led 71, webos2 45, webos3 50, sm5 69, m4210n 51, m4210c 53, m4212c 53, wv50 77, wv30 75, ws10 77, vl10 42, ls75 68, se3 82, lv35 65, bu50rg 125
`de` | TileX | m4224 43, m3204 59, m4214 56, wv 75, m4210n 51, wv50 77, wv30 76, ws10 77, vl10 42, se3 83, lv35 65
`df` | TileY | m4224 43, m3204 59, m4214 56, wv 75, m4210n 52, wv50 78, wv30 76, ws10 77, vl10 42, se3 83, lv35 65
`dg` | TileWidth | m4224 43, m3204 59, m4214 56, wv 75, m4210n 52, m4210c 54, m4212c 54, wv50 78, wv30 76, ws10 77, vl10 42, se3 83, lv35 65
`dh` | TileHeight | m4224 43, m3204 59, m4214 56, wv 75, m4210n 52, m4210c 54, m4212c 54, wv50 78, ws10 77, vl10 42, se3 83, lv35 66
`di` | TileId | m4224 43, m3204 59, m4214 56, wv 74, signage 65, led 72, webos2 45, webos3 50, sm5 69, m4210n 53, m4210c 55, m4212c 55, wv50 77, wv30 75, ws10 77, vl10 42, ls75 68, se3 83, lv35 65, bu50rg 125
`dj` | NaturalMode | m4224 43, m3204 59, m4214 56, wv 75, signage 65, led 72, webos2 45, webos3 50, sm5 69, m4212c 55, wv50 78, wv30 76, ws10 78, vl10 43, ls75 68, se3 84, lv35 66
`dl` | Elapsed | m4224 60, m3204 76, m4214 73, wv 76, ws 63, signage 63, led 70, webos2 43, webos3 48, sm5 67, ls75 66, se3 81, lv35 63
`dn` | Temperature | m4224 43, m3204 59, m4214 56, wv 66, ws 55, signage 62, led 69, webos2 43, webos3 48, sm5 67, m4210n 53, m4210c 56, m4212c 56, wv50 79, wv30 77, ws10 78, vl10 43, ls75 66, se3 81, lv35 63, bu50rg 124
`dn` | Temperatures | wv50 79, se3 81, lv35 63
`do` | AutoSwitch | wv 75
`do` | FanControl | webos3 60, wv50 78, wv30 76
`dp` | Lamp | m4224 43, m3204 59, m4214 56, m4210c 56, m4212c 56, ws10 79, vl10 44
`dr` | Inverter | m4210n 53
`ds` | PcPower | ws 55, m4210n 54, wv50 81
`dt` | PcControl | ws 55, m4210n 54, wv50 81
`du` | AutoVolume | m4224 43, m3204 59, m4214 56, m4212c 57, vl10 44
`dv` | Speaker | m4224 43, m3204 59, m4214 56, wv 65, ws 55, webos2 47, webos3 53, sm5 71, m4212c 57, wv50 73, wv30 71, ws10 79, vl10 44, ls75 70
`dw` | FanStatus | m4224 43, m3204 59, m4214 56, wv 76, signage 78, led 83, webos3 60, wv50 79, wv30 76, ws10 78, vl10 43
`dx` | PictureMode | m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 59, led 67, webos2 38, webos3 43, sm5 62, wv50 70, wv30 68, ws10 78, vl10 43, ls75 61, se3 75, lv35 57, bu50rg 121
`dy` | SoundMode | m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 61, led 68, webos2 40, webos3 44, sm5 64, wv50 72, wv30 70, ws10 78, vl10 43, ls75 63, se3 77, lv35 59, bu50rg 122
`dz` | TileStatus | wv 74, signage 65, led 72, webos2 45, webos3 50, sm5 69, wv50 77, wv30 75, ws10 76, ls75 68, se3 83, lv35 65, bu50rg 125
`e` | PipInput | plasma 49, mu60 54, mu42 51
`fI` | PowerSavingAlternate | m4224 69, m3204 85, m4214 82
`fa` | Clock | m4224 43, m3204 59, m4214 56, m4212c 58
`fa` | ClockMode | signage 61, led 68, webos2 40, webos3 44, sm5 64, bu50rg 123
`fa` | Date | wv 71, ws 65, signage 61, led 68, webos2 40, webos3 44, sm5 64, wv50 73, wv30 71, ws10 81, ls75 63, se3 78, lv35 60, bu50rg 123
`fb` | DaysOn | m4224 63, m4212c 59
`fb` | OnSchedule | ws 56, webos2 40, webos3 45, sm5 64, ls75 63, se3 78, lv35 60
`fb` | ReadDaysOn | m4224 63, m4212c 59
`fc` | DaysOff | m4224 63, m4212c 59
`fc` | OffSchedule | ws 56, webos2 40, webos3 45, sm5 64, ls75 63, se3 78, lv35 60
`fc` | ReadDaysOff | m4224 63, m4212c 59
`fd` | TimerOn | m4224 43, m3204 59, m4214 56, wv 65, ws 56, led 84, webos2 41, webos3 46, sm5 65, m4212c 60, wv50 74, wv30 72, ws10 82, ls75 64, se3 79, lv35 61, bu50rg 134
`fd` | TimerOn (16 or 21 slots) | uh 110
`fe` | TimerOff | m4224 43, m3204 59, m4214 56, wv 65, ws 56, led 85, webos2 41, webos3 45, sm5 65, m4212c 61, wv50 74, wv30 72, ws10 81, ls75 64, se3 79, lv35 61, bu50rg 134
`fe` | TimerOff (16 or 21 slots) | uh 111
`ff` | Sleep | m4224 43, m3204 60, m4214 57, wv 65, ws 55, m4212c 62, wv50 75, wv30 73, ws10 79, vl10 44
`fg` | AutoOff | wv 65, ws 55, wv50 76, wv30 74, se3 80, lv35 62
`fg` | AutoSleep | m4224 43, m3204 60, m4214 57, m4212c 62, ws10 79, vl10 44
`fg` | NoSignalPowerOff | signage 62, led 69, webos2 42, webos3 47, sm5 66, ls75 65, bu50rg 123
`fh` | PowerOnDelay | m4224 43, m3204 60, m4214 57, wv 65, ws 55, signage 65, led 72, webos2 46, webos3 51, sm5 70, m4212c 63, wv50 75, wv30 73, ws10 79, vl10 44, ls75 69, lv35 64, bu50rg 126
`fi` | Language | m4224 43, m3204 60, m4214 57, wv 73, ws 55, signage 62, led 69, uh 95, webos2 42, webos3 47, sm5 66, m4212c 63, wv50 76, wv30 74, ws10 80, vl10 45, ls75 65, se3 80, lv35 62, bu50rg 123
`fj` | Dpm | m4224 43, m3204 60, m4214 57, wv 65, ws 55, signage 65, led 72, webos2 46, webos3 50, sm5 70, m4212c 64, wv50 78, wv30 74, ws10 80, vl10 45, ls75 69, bu50rg 126
`fk` | Reset | m4224 43, m3204 60, m4214 57, wv 65, ws 55, signage 62, led 69, webos2 43, webos3 48, sm5 67, m4212c 64, wv50 77, wv30 75, ws10 80, vl10 45, ls75 66, se3 81, lv35 63, bu50rg 124
`fl` | PowerSaving | m4224 44, m3204 60, m4214 57, vl10 45
`fo` | PowerIndicator | m4224 44, m3204 60, m4214 57, webos3 61, ws10 80, vl10 45
`fo` | StandbyLight | ws 55, wv50 76
`fp` | Logo | m3204 60, m4214 57
`fp` | PowerLight | ws 55, wv50 76
`fq` | HorizontalPosition | m4224 44, wv 65, ws 56, signage 69, webos2 48, webos3 54, sm5 72, wv50 71, wv30 70, ws10 82, vl10 45, se3 76, lv35 58
`fr` | VerticalPosition | m4224 44, wv 65, ws 56, signage 69, webos2 49, webos3 55, sm5 73, wv50 72, wv30 70, ws10 82, vl10 45, se3 77, lv35 59
`fs` | HorizontalSize | signage 70, webos2 49, webos3 55, sm5 73, se3 77, lv35 59
`fs` | Width | m4224 44, wv 65, ws 56, wv50 72, wv30 70, ws10 82, vl10 46
`ft` | Height | m4224 44, vl10 46
`fu` | ChangeTimerInput | wv50 75
`fu` | TimerInput | m4224 44, m3204 60, m4214 57, wv 72, ws 68, webos2 42, webos3 46, sm5 66, wv50 75, wv30 73, ws10 82, ls75 65, se3 80, lv35 62
`fw` | WakeOnLan | signage 70, led 76, webos2 49, webos3 55, sm5 73, bu50rg 128
`fx` | Time | wv 71, ws 65, signage 61, led 68, webos2 40, webos3 44, sm5 64, wv50 73, wv30 72, ws10 81, ls75 63, se3 78, lv35 60, bu50rg 123
`fy` | Serial number | m4224 72, m3204 86, m4214 83, wv 76, ws 65, signage 63, led 70, webos2 43, webos3 48, sm5 67, ls75 66, se3 81, lv35 63
`fz` | Software version | m4224 73, m3204 87, m4214 84, wv 77, ws 65, signage 63, led 70, webos2 43, webos3 48, sm5 67, ls75 66, se3 81, lv35 63
`i` | Input | plasma 47, mu60 52, mu42 49
`j` | AdjustmentMode | mu60 55, mu42 52
`j` | RemoteAdjustment | plasma 49, mu60 55, mu42 52
`jm` | RedGain | wv 66, ws 55, signage 63, led 70, webos2 44, webos3 48, sm5 68, wv50 80, wv30 78, ws10 75, ls75 67, se3 82, lv35 64, bu50rg 124
`jn` | GreenGain | wv 66, ws 55, signage 63, led 70, webos2 44, webos3 49, sm5 68, wv50 80, wv30 78, ws10 75, ls75 67, se3 82, lv35 64, bu50rg 124
`jo` | BlueGain | wv 66, ws 55, signage 63, led 70, webos2 44, webos3 49, sm5 68, wv50 80, wv30 78, ws10 75, ls75 67, se3 82, lv35 64, bu50rg 124
`jp` | Ism | px 39, dvr 137, lb 101, lw 152, tv 8, m4224 43, m3204 59, m4214 56, wv 73, ws 55, signage 68, led 75, lc2d 58, lc7d 90, lg60 134, webos2 48, webos3 53, sm5 72, m4210c 51, m4212c 51, mw71 36, pm1m 38, pz61 41, wv50 76, wv30 74, ws10 75, vl10 41, lv35 62
`jp` | Orbiter | early_tv 27
`jq` | BrightnessControl | signage 59, led 66, bu50rg 121
`jq` | EnergySaving | lw 152, tv 9, oled 33, wv 68, ws 55, lh20 114, webos2 38, webos3 42, sm5 62, wv50 70, wv30 68, ws10 75, ls75 61, se3 75, lv35 57, bf60 18, lh90 118, ld420 156, lx9500 186, lx6500 188, au810 18
`jq` | LowPower | px 40, dvr 137, lb 101, lc2d 58, lc7d 90, mw71 36, pm1m 38, pz61 41, bx220 30, an110 40, dx630 36, bx501b 36, bx401c 36, dx540 34, rdjt90 30
`jq` | PowerSaving | lg60 134
`jq` | WhiteWash | early_tv 27
`jr` | OrbiterTime | px 40, dvr 137, lb 101, lc2d 58, pm1m 38, pz61 41
`js` | OrbiterPixels | px 40, dvr 137, lb 101, lc2d 58, pm1m 38, pz61 41
`jt` | PictureSize | px 40, mw71 36, pz61 41, px10 38
`ju` | AutoConfigure | px 40, lb 101, lw 152, tv 12, oled 33, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 69, lg60 134, lh20 114, webos2 48, webos3 54, sm5 72, m4210n 49, m4210c 52, m4212c 52, mw71 36, pm1m 38, pz61 41, wv50 72, wv30 70, ws10 75, vl10 41, se3 77, lv35 59, bx220 30, bg630 63, an110 40, dx630 36, lg90 136, lh90 118, ld420 156, lx9500 186, lx6500 188, pw1000 121, bx327 35, bx403b 36, bx501b 36, bx401c 36, dx540 34, rdjt90 30, cf3dat 47
`jv` | Equalizer | tv 8, oled 33, bf60 17, au810 17, pw1000 118
`jw` | RedGain | m4210n 50, bx220 30, dx630 36, bx403b 35, bx501b 36, bx401c 36, dx540 34, rdjt90 30
`jx` | Read/change Set ID | led 86
`jy` | GreenGain | m4210n 50, bx220 30, dx630 36, bx403b 36, bx501b 36, bx401c 36, dx540 34, rdjt90 30
`jz` | BlueGain | m4210n 50, bx220 30, dx630 36, bx403b 36, bx501b 36, bx401c 36, dx540 34, rdjt90 30
`k` | Contrast | plasma 47, mu60 53, mu42 50
`k$` | Blue | early_tv 27, px 39, dvr 137, pm1m 37, pz61 40
`k$` | BlueMax3C | lb 100
`k$` | BlueMax50 | lb 100
`ka` | Power | early_tv 24, px 37, dvr 135, lb 99, lw 150, tv 7, oled 30, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 59, led 66, lc2d 56, lc7d 89, lg60 132, lh20 113, webos2 38, webos3 42, sm5 62, m4210n 44, m4210c 44, m4212c 44, mw71 33, pm1m 35, pz61 38, wv50 70, wv30 68, ws10 72, vl10 39, ls75 61, se3 75, lv35 57, bu50rg 121, bx220 28, bg630 60, an110 38, dx630 34, bf60 11, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 11, pw1000 113, bx327 33, bx403b 34, bx501b 34, bx401c 34, dx540 32, rdjt90 28, cf3dat 45
`ka` | PowerOff | ln 7
`ka` | PowerOnStatus | ln 7
`ka` | PowerStatus | vl10 39
`kb` | Input | early_tv 24, px 37, dvr 135, m4224 43, m4214 56, lc2d 56, lc7d 89, m4210n 44, m4210c 44, m4212c 44, mw71 33, pm1m 35, pz61 38, vl10 39, bx220 28, an110 38, dx630 34, dx540 32, rdjt90 28
`kc` | Aspect | early_tv 25, px 37, dvr 135, lb 99, lk 113, lw 150, tv 7, oled 30, m4224 43, m3204 59, m4214 56, wv 68, ws 58, signage 59, led 66, lc2d 56, lc7d 89, lg60 132, lh20 113, webos2 38, webos3 42, sm5 62, m4210n 45, m4210c 45, m4212c 45, mw71 33, pm1m 35, pz61 38, wv50 70, wv30 68, ws10 72, vl10 39, ls75 61, se3 75, lv35 57, bu50rg 121, bx220 28, bg630 60, an110 38, dx630 34, bf60 12, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 12, pw1000 113, bx327 33, bx403b 34, bx501b 34, bx401c 34, dx540 32, rdjt90 28, cf3dat 45
`kd` | ScreenMute | early_tv 25, px 37, dvr 135, lb 99, lw 150, tv 7, oled 31, m4224 43, m3204 59, m4214 56, ws 55, lc2d 56, lc7d 89, lg60 132, lh20 113, m4210n 45, m4210c 45, m4212c 45, mw71 33, pm1m 35, pz61 38, wv50 83, ws10 72, vl10 39, bx220 28, bg630 60, an110 38, dx630 35, bf60 13, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 13, pw1000 114, bx327 34, bx403b 34, bx501b 35, bx401c 35, dx540 33, rdjt90 28, cf3dat 45
`kd` | ScreenOff | signage 64, led 71, webos2 45, webos3 50, sm5 69, ls75 68, se3 82, lv35 64, bu50rg 125
`ke` | AudioEnabled | early_tv 25, lb 99, lw 150, tv 7, oled 31, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 61, led 68, lc7d 89, lg60 132, lh20 113, webos2 40, webos3 44, sm5 64, m4210n 46, m4210c 46, m4212c 46, mw71 33, pz61 38, wv50 73, wv30 71, ws10 72, vl10 39, ls75 63, se3 77, lv35 59, bu50rg 122, bg630 64, bf60 13, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 13, pw1000 114, cf3dat 45
`ke` | AudioMute | px 37, dvr 135, lc2d 56, pm1m 35, rdjt90 28
`kf` | Volume | early_tv 25, px 37, dvr 135, lb 99, lw 150, tv 7, oled 31, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 61, led 68, lc2d 56, lc7d 89, lg60 132, lh20 113, webos2 40, webos3 44, sm5 64, m4210n 46, m4210c 46, m4212c 46, mw71 33, pm1m 35, pz61 38, wv50 73, wv30 71, ws10 72, vl10 39, ls75 63, se3 78, lv35 60, bu50rg 122, bg630 64, bf60 13, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 13, pw1000 114, rdjt90 28, cf3dat 45
`kg` | Contrast | early_tv 25, px 37, dvr 135, lb 99, lw 150, tv 7, oled 31, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 60, led 67, lc2d 56, lc7d 89, lg60 132, lh20 113, webos2 39, webos3 43, sm5 62, m4210n 47, m4210c 47, m4212c 47, mw71 34, pm1m 36, pz61 38, wv50 70, wv30 69, ws10 73, vl10 40, ls75 61, se3 75, lv35 57, bu50rg 121, bx220 28, bg630 61, an110 38, dx630 35, bf60 14, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 14, pw1000 115, bx327 34, bx403b 35, bx501b 35, bx401c 35, dx540 33, rdjt90 29, cf3dat 45
`kh` | Brightness | early_tv 25, px 37, dvr 135, lb 99, lw 150, tv 7, oled 31, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 60, led 67, lc2d 56, lc7d 89, lg60 132, lh20 113, webos2 39, webos3 43, sm5 63, m4210n 47, m4210c 47, m4212c 47, mw71 34, pm1m 36, pz61 38, wv50 71, wv30 69, ws10 73, vl10 40, ls75 62, se3 76, lv35 58, bu50rg 121, bx220 29, bg630 61, an110 39, dx630 35, bf60 14, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 14, pw1000 115, bx327 34, bx403b 35, bx501b 35, bx401c 35, dx540 33, rdjt90 29, cf3dat 45
`ki` | Color | early_tv 25, px 38, dvr 135, lb 99, lw 150, tv 7, oled 31, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 60, led 67, lc2d 57, lc7d 89, lg60 133, lh20 113, webos2 39, webos3 43, sm5 63, m4210c 48, m4212c 48, mw71 34, pm1m 36, pz61 39, wv50 71, wv30 69, ws10 73, vl10 40, ls75 62, se3 76, lv35 58, bu50rg 122, bx220 29, bg630 61, an110 39, dx630 35, bf60 14, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 14, pw1000 115, bx327 34, bx403b 35, bx501b 35, bx401c 35, dx540 33, rdjt90 29, cf3dat 46
`kj` | Tint | early_tv 25, px 38, dvr 136, lb 99, lw 151, tv 8, oled 32, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 60, led 67, lc2d 57, lc7d 90, lg60 133, lh20 113, webos2 39, webos3 43, sm5 63, m4210c 48, m4212c 48, mw71 34, pm1m 36, pz61 39, wv50 71, wv30 69, ws10 73, vl10 40, ls75 62, se3 76, lv35 58, bu50rg 122, bx220 29, bg630 61, an110 39, dx630 35, bf60 14, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 14, pw1000 116, bx327 34, bx403b 35, bx501b 35, bx401c 35, dx540 33, rdjt90 29, cf3dat 46
`kk` | Sharpness | early_tv 25, px 38, dvr 136, lb 100, lw 151, tv 8, oled 32, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 60, led 67, lc2d 57, lc7d 90, lg60 133, lh20 114, webos2 39, webos3 43, sm5 63, m4210c 49, m4212c 49, mw71 34, pm1m 36, pz61 39, wv50 71, wv30 69, ws10 73, vl10 40, ls75 62, se3 76, lv35 58, bu50rg 122, bx220 29, bg630 62, an110 39, dx630 35, bf60 15, lg90 135, lh90 118, ld420 156, lx9500 186, lx6500 188, au810 15, pw1000 116, bx327 34, bx403b 35, bx501b 35, bx401c 35, dx540 33, rdjt90 29, cf3dat 46
`kl` | Osd | early_tv 25, px 38, dvr 136, lb 100, lw 151, tv 8, oled 32, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 73, led 79, lc2d 57, lc7d 90, lg60 133, lh20 114, webos2 53, webos3 61, m4210n 48, m4210c 49, m4212c 49, mw71 34, pm1m 36, pz61 39, wv50 79, wv30 77, ws10 73, vl10 40, bu50rg 130, bx220 29, bg630 62, an110 39, dx630 35, bf60 15, lg90 135, lh90 118, ld420 156, lx9500 186, lx6500 188, au810 15, pw1000 116, bx327 35, bx403b 35, bx501b 35, bx401c 35, dx540 33, rdjt90 29, cf3dat 46
`km` | KeyLock | ws 55, signage 65, led 72, webos2 46, webos3 51, sm5 70, wv50 79, ws10 74, ls75 69, bu50rg 126, bg630 62
`km` | RemoteLock | early_tv 25, px 38, dvr 136, lb 100, lw 151, tv 8, oled 32, m4224 43, m3204 59, m4214 56, lc2d 57, lc7d 90, lg60 133, lh20 114, m4210n 48, m4210c 49, m4212c 49, mw71 34, pm1m 36, pz61 39, vl10 41, bx220 29, an110 39, dx630 35, bf60 15, lg90 135, lh90 118, ld420 156, lx9500 186, lx6500 188, au810 15, pw1000 117, bx327 35, bx403b 35, bx501b 35, bx401c 35, dx540 33, rdjt90 29, cf3dat 46
`kn` | IrisMode | au810 16
`kn` | Pip | early_tv 26, px 38, dvr 136, lb 100, mw71 35, pz61 39
`kp` | PipSound | early_tv 26
`kp` | SplitZoom | mw71 35, pm1m 36, pz61 39
`kq` | PipPosition | early_tv 26, px 38, dvr 136, lb 100, mw71 35, pz61 39
`kr` | Treble | early_tv 26, px 38, dvr 136, lw 151, tv 8, wv 65, lc2d 57, lc7d 90, lg60 133, lh20 114, mw71 35, pm1m 37, pz61 39, wv50 72, wv30 71, ws10 74, lg90 135, lh90 118, ld420 156, lx9500 186, lx6500 188
`ks` | Bass | early_tv 26, px 38, dvr 136, lw 151, tv 8, wv 65, lc2d 57, lc7d 90, lg60 133, lh20 114, mw71 35, pm1m 37, pz61 40, wv50 73, wv30 71, ws10 74, lg90 135, lh90 118, ld420 156, lx9500 186, lx6500 188
`kt` | Balance | early_tv 26, px 39, dvr 136, lb 100, lw 151, tv 8, oled 32, m4224 43, m3204 59, m4214 56, wv 65, ws 55, signage 61, led 68, lc2d 57, lc7d 90, lg60 133, lh20 114, webos2 39, webos3 44, sm5 63, m4210n 48, m4210c 50, m4212c 50, mw71 35, pm1m 37, pz61 40, wv50 72, wv30 70, ws10 74, vl10 41, ls75 62, se3 77, lv35 59, bu50rg 122, bf60 16, lg90 135, lh90 118, ld420 156, lx9500 186, lx6500 188, au810 16, pw1000 117, cf3dat 46
`ku` | ColorTemperature | early_tv 27, px 39, dvr 136, lb 100, m4224 43, m3204 59, m4214 56, lc2d 57, lc7d 90, lg60 133, lh20 114, m4210n 49, m4210c 50, m4212c 50, mw71 35, pm1m 37, pz61 40, vl10 41, bx220 29, bg630 62, an110 40, dx630 35, lg90 135, lh90 118, pw1000 118, bx327 35, bx403b 35, bx501b 35, bx401c 35, dx540 33, rdjt90 29, cf3dat 46
`kv` | Red | early_tv 27, px 39, dvr 137, pm1m 37, pz61 40
`kv` | RedMax3C | lb 100
`kv` | RedMax50 | lb 100
`kw` | Green | early_tv 27, px 39, dvr 137, pm1m 37, pz61 40
`kw` | GreenMax3C | lb 100
`kw` | GreenMax50 | lb 100
`kx` | Freeze | signage 73, led 79, webos2 53, webos3 59, bu50rg 130
`ky` | PipInput | early_tv 27, px 39, dvr 137, mw71 36, pz61 40
`kz` | Abnormal | early_tv 27, px 39, lb 101, m4224 43, m3204 59, m4214 56, ws 55, m4210c 51, m4212c 51, mw71 36, pm1m 38, pz61 40, ws10 74, vl10 41
`m` | PictureVisible | plasma 47, mu60 52, mu42 49
`ma` | AnalogTune | lk 115
`ma` | Channel | px 40, pz61 41
`ma` | DigitalTune | lk 115
`ma` | NordicIrishTune | lk 115
`ma` | Programme | lb 101
`ma` | Tune | lw 152, tv 9, oled 34, dvr 137–138, lg90 136–137, lh90 118–119, ld420 156–157, lx9500 186–187, lx6500 188–189
`ma` | TuneMajorMinor | tv 10
`mb` | ChannelAdd | px 40, dvr 138, lw 153, tv 10, oled 34, lc2d 59, lc7d 91, lg60 135, lh20 115, pz61 41, lg90 137, lh90 119, ld420 157, lx9500 187, lx6500 189, cf3dat 46
`mc` | Key | px 41, dvr 138, lb 102, lk 115, lw 153, ln 10, tv 10, commercial_tv 31, oled 34, m4224 43, m3204 59, m4214 56, wv 76, ws 61, signage 62, led 69, lc2d 59, lc7d 91, lg60 135, lh20 115, webos2 43, webos3 48, sm5 67, m4210c 52, m4212c 52, mw71 36, pm1m 38, pz61 41, wv50 79, wv30 77, ws10 76, vl10 42, ls75 66, se3 81, lv35 63, bu50rg 124, bg630 64, dx630 36, bf60 18, lg90 137, lh90 119, ld420 157, lx9500 187, lx6500 189, au810 18, pw1000 119, bx327 36, bx403b 36, bx501b 36, bx401c 36, dx540 34, cf3dat 47
`md` | BlockAtsc | oled 35
`md` | BlockDvb | oled 36
`mg` | Backlight | lw 153, tv 10, oled 34, ws 55, signage 64, led 71, lc7d 91, lg60 135, lh20 115, webos2 45, webos3 49, sm5 69, wv50 80, ls75 68, se3 82, lv35 64, lg90 137, lh90 119, ld420 157, lx9500 187, lx6500 189
`mi` | FailOver | oled 36, wv 65, ws 55, signage 66, led 73, webos2 46, webos3 51, sm5 70, wv50 76, wv30 74, ws10 76, ls75 69, bu50rg 126
`mj` | Fail-over priorities | signage 66, led 73, oled 36, webos2 46, webos3 51, sm5 70, wv50 77, ws10 76
`mj` | Priorities | wv 74, ws 62, wv30 75, ls75 69
`mn` | AutoPowerOff | webos2 42, webos3 47, sm5 66
`mn` | AutomaticStandby | wv 65, ws 55, wv50 75, wv30 73, ws10 76, ls75 65, se3 80, lv35 62
`mn` | NoIrPowerOff | signage 62, led 69, bu50rg 123
`mt` | BluMaintenance | webos3 61, wv50 83
`mu` | BrightnessReading | led 88, webos3 61, wv50 82
`nm` | BlackLevel | bg630 63, cf3dat 47
`np` | EnergySaving | bg630 63, pw1000 119, bx327 35, bx403b 36, cf3dat 47
`nr` | MonitorOut | bg630 64
`ns` | PictureMode | bg630 64, cf3dat 47
`p` | Power | plasma 46, mu60 52, mu42 49
`p` | PowerSource | plasma 46, mu60 52, mu42 49
`r` | Aspect | plasma 47, mu60 52, mu42 49
`s` | Sharpness | plasma 48, mu60 53, mu42 50
`sd` | DaylightEnd | signage 68, led 75, webos2 47, webos3 53, sm5 71, ls75 70, bu50rg 127
`sd` | DaylightOff | signage 68, led 75, webos2 47, webos3 53, sm5 71, ls75 70, bu50rg 127
`sd` | DaylightSaving | signage 68, led 75, webos2 47, webos3 53, sm5 71, ls75 70, bu50rg 127
`sd` | DaylightStart | signage 68, led 75, webos2 47, webos3 53, sm5 71, ls75 70, bu50rg 127
`sm` | BrightnessScheduling | signage 71, led 77, webos2 51, webos3 57, wv50 81
`sn 0B` | DpmWake | signage 78, led 83, webos2 51, webos3 57, bu50rg 133
`sn 0C` | PmMode | signage 68, led 75, webos2 48, webos3 53, sm5 72, bu50rg 127
`sn 0D` | AlwaysOff | signage 73, led 79, webos2 53, webos3 59, bu50rg 130
`sn 0E` | QuickStart | uh 115, bu50rg 137
`sn 16` | TimeSync | signage 70, led 77, webos2 50, webos3 56, sm5 74, bu50rg 129
`sn 1A` | HolidayMode | webos3 59
`sn 1B` | Holiday read and delete (`holiday_at`, `holiday_list` keep the raw reply) | webos3 60
`sn 1B` | HolidaySchedule | webos3 60
`sn 52` | ApplyAll | signage 78, led 84, bu50rg 133
`sn 76` | Multichannel | signage_update 80, led 85, bu50rg 135
`sn 80` | IP mode | signage 69, led 76, webos2 48, webos3 54, sm5 72
`sn 81` | DNS | signage 69, led 76, webos2 48, webos3 54, sm5 72
`sn 82` | ApplyNetwork | signage 69, led 76, webos2 48, webos3 54, sm5 72, bu50rg 128
`sn 82` | Current network, raw or typed via `wired_network()` (12 decimal digits each for IP, mask, gateway and DNS, packed or spaced as parser options) | signage 69, led 76, webos2 48, webos3 54, sm5 72
`sn 83` | StudioMode | webos2 50, webos3 56
`sn 84` | LanChain | signage 71, led 77, webos2 50, webos3 56
`sn 85` | ContentRotation | signage 71, led 77, webos2 50, webos3 56, bu50rg 129
`sn 87` | ScanInversion | signage 71, led 87, webos2 51, webos3 57
`sn 88` | Beacon | signage 71, led 77, webos2 51, webos3 57, bu50rg 129
`sn 89` | RotationAspect | webos2 51, webos3 57
`sn 8B` | PcPower | led 87, bu50rg 136
`sn 90` | WirelessWake | signage 73, led 79, webos2 53, webos3 59, bu50rg 130
`sn 91` | JustScan | webos3 59
`sn 92` | DualScreenOff | webos3 60
`sn 99` | HdmiIt | signage 73, led 80, bu50rg 130
`sn 9A` | Weekly | signage 74
`sn 9B` | Holiday | signage 74, led 80, bu50rg 131
`sn 9B` | SingleHoliday | signage 74, led 80, bu50rg 131
`sn 9C` | Upnp | signage 75, led 81, webos2 53, bu50rg 132
`sn 9D` | DashboardLock | signage 75, led 81, bu50rg 132
`sn 9E` | UsbLock | signage 75, led 81, bu50rg 132
`sn 9F` | WifiLock | signage 75, led 81, bu50rg 132
`sn A0` | ScreenShareLock | signage 76, led 81, uh 107, bu50rg 132
`sn A1` | AutoBackup | signage 76, led 82
`sn A1` | StorageBackup | signage 76, led 82, bu50rg 132
`sn A2` | AnalogAudio | signage 76, led 82
`sn A3` | BootLogo | signage 76, led 82, bu50rg 133
`sn A4` | SoftAp | signage 76, led 82, bu50rg 133
`sn A5` | NaturalSize | signage 77, led 83
`sn A6` | ClearNoise | signage 77
`sn A7` | Change PIN/password | signage 77, led 89
`sn A8` | Play | commercial_tv 33, signage 77, led 83, bu50rg 133
`sn A9` | NoSignalImage | signage 77, led 83, bu50rg 133
`sn AA` | AudioOut | signage 77, led 83, bu50rg 133
`sn AB` | BrightnessRange | led 89
`sn AD` | Gamma | led 86, bu50rg 135
`sn AE` | BlackLevel | led 86, bu50rg 135
`sn AF` | DeepColor | led 86, bu50rg 136
`sn B0` | SyncMode | led 86, bu50rg 136
`sn B1` | InputManager | led 87, bu50rg 136
`sn B7` | FrameControl | signage_update 80, led 87
`sn B8` | LCIN008 power and brightness | led 85
`sn BE` | AutoPictureLevel | led 87, bu50rg 136
`sn C1` | LocalDimming | led 87
`sn C2` | Stereo | led 88, bu50rg 136
`sn C3` | UsbToHdBaseT | led 89
`sn C4` | HdrPicture | led 88, bu50rg 137
`sn C5` | ToneMapping | led 88, bu50rg 137
`sn C6` | DimmingLevel | led 89
`sn C7` | Quiet | led 89
`sn CB` | Transfer control | led 85
`sn D6` | Calibration | led 89, bu50rg 137
`ss` | BrightnessSchedule | signage 72, led 78, webos2 52, webos3 58, wv50 81
`sv 02` | Signal | signage 67, led 74, webos2 47, webos3 52, sm5 71, ls75 70, bu50rg 127
`sv 03` | PowerStatus | signage 67, led 74, webos2 47, webos3 52, sm5 71, bu50rg 127
`sv 05` | LuminanceFault | signage 67, webos3 52, wv50 82
`sv 06` | ActiveSensor | signage 67, webos3 52, wv50 82
`sv 07` | TemperatureSensors | signage 67, led 74, webos3 52, wv50 82
`sv 08` | LastTemperatures | signage 67, webos3 52, wv50 82
`sv 09` | Fan speeds | led 74
`sv 09` | FanSpeed | signage 67, webos3 52, wv50 82
`sv 10` | ScreenFault | signage 67, led 74, webos2 47, webos3 52, sm5 71, ls75 70
`sv 16` | Humidity | led 74
`sv 17` | Illumination | led 74
`sv 18` | Orientation | led 74
`sx` | RedOffset | signage 64, led 71, webos2 44, webos3 49, sm5 68, ls75 67, bu50rg 125
`sy` | GreenOffset | signage 64, led 71, webos2 44, webos3 49, sm5 68, ls75 67, bu50rg 125
`sz` | BlueOffset | signage 64, led 71, webos2 44, webos3 49, sm5 68, ls75 67, bu50rg 125
`t` | Tint | plasma 48, mu60 53, mu42 50
`ta` | Pivot | webos2 50, webos3 56
`tg` | ContentSync | signage 71, led 77, webos2 50, webos3 56, sm5 74, bu50rg 129
`th` | OsdRotation | signage 70, led 76, webos2 49, webos3 55, sm5 73, bu50rg 128
`ti` | IntelligentAuto | signage 70, webos2 49, webos3 55, sm5 73
`tn` | InitialSettingsReset | webos2 50, webos3 56, sm5 74
`to` | LocalLock | signage 66, led 73, webos2 47, webos3 52, sm5 71, ls75 70, bu50rg 127
`tp` | RemoteLock | signage 66, led 73, webos2 47, webos3 52, sm5 71, ls75 69, bu50rg 126
`tr` | PowerOnStatus | signage 70, led 76, webos2 49, webos3 55, sm5 73, bu50rg 128
`tz` | ScreenFaultDetection | signage 67, led 88, webos2 47, webos3 53, sm5 71, ls75 70
`u` | PipSound | plasma 49, mu60 55, mu42 52
`v` | Volume | plasma 47, mu60 53, mu42 50
`w` | AudioEnabled | plasma 47, mu60 52, mu42 49
`x` | PipPosition | plasma 49, mu60 55, mu42 52
`xb` | ExternalInput | px 41, dvr 138, m4224 44, m3204 60, m4214 57, lc2d 59, lc7d 91, m4210n 54, m4212c 65, vl10 46, bx220 30, an110 40, dx630 36, bx327 35, bx403b 36, bx501b 36, bx401c 36, dx540 34, rdjt90 30, cf3dat 47
`xb` | Input | lb 102, lk 116, lw 153, ln 10, tv 11, oled 35, wv 68, ws 68, signage 59, signage_update 60, led 66, uh 92, lg60 132, lh20 113, webos2 38, webos3 42, sm5 62, wv50 70, wv30 68, ws10 83, ls75 61, se3 75, lv35 57, bu50rg 121, bg630 63, bf60 18, lg90 134, lh90 117, ld420 155, lx9500 185, lx6500 187, au810 18, pw1000 119
`xb` | SiApp | bu50rg 121
`xc` | MultiScreen | signage 72, led 78, webos2 52, webos3 58, bu50rg 129
`xd` | PaneAspect | signage 72, led 79, webos2 52, webos3 58, bu50rg 130
`xe` | PaneBlank | signage 73, led 79, webos2 53, webos3 59, bu50rg 130
`xt` | ThreeD | lw 154, tv 11, pw1000 120, cf3dat 48
`xu` | ColorTemperature | lw 151, tv 8, oled 32, wv 65, ws 56, signage 60, led 67, webos2 39, webos3 43, sm5 63, wv50 71, wv30 69, ws10 83, ls75 62, se3 76, lv35 58, bu50rg 122, bf60 16, ld420 156, lx9500 186, lx6500 188, au810 16
`xv` | ThreeDBalance | lw 154
`xv` | ThreeDColor | tv 11
`xv` | ThreeDDepth | lw 154, tv 11, cf3dat 48
`xv` | ThreeDGenre | ln 11, tv 12
`xv` | ThreeDNormal | tv 11
`xv` | ThreeDOptimization | lw 154
`xv` | ThreeDOrder | lw 154, tv 11, pw1000 121, cf3dat 48
`xv` | ThreeDSize | lw 154
`xv` | ThreeDSound | tv 11
`xv` | ThreeDViewpoint | lw 154, tv 11, cf3dat 48
`xy` | ExternalPipInput | px 41, dvr 138
`xy` | PipInput | lb 102
`z` | Pip | plasma 49, mu60 54, mu42 51

### M3800S/M2900S command reference

All rows use the `m3800::Command` codec. Data is three decimal digits.

Letter | Operation | Data | Viewer page
---|---|---|---
`k` | Power | 000 off, 001 on | 27
`l` | Source | 000 RGB, 001 DVI | 27
`m` | Brightness | 000–100 | 28
`n` | Contrast | 000–100 | 28
`p` | ColorTemperature | 000 normal, 001 cool, 002 warm, 003 user | 29
`q` | Resolution | 000 1366×768, 001 1360×768, 002 1024×768 | 29
`r` | Zoom | 000 normal, 001 zoom, 002 full | 30
`s` | AutoAdjust | 000 | 30

### RL-JA20 command reference

All rows use `rlja20::Function`. Data is two hex digits; `FF` reads the status.

Code | Operation | Data | Page
---|---|---|---
`k00` | Power | 00 off, 01 on | 59
`k01` | Input | 00 A-RGB1, 01 A-RGB2, 02 D-RGB, 03 Video, 04 S-Video, 05 Component | 59
`k02` | Aspect | 00 16:9, 01 4:3, 02–05 Zoom 1–4 | 59
`k03` | ScreenMute | 00 picture on, 01 picture off | 59
`k04` | SubInput | as Input | 59
`k30`–`k34` | Contrast, Brightness, Color, Tint, Sharpness | 00–64 | 60
`k36`–`k3b` | ColorR, ColorG, ColorB, ColorTemperatureR/G/B | 00–64 | 61
`k41` | TwinPicture | 00 full, 01 twin 1, 02 twin 2 | 62
`k54` | AudioEnabled | 00 mute on, 01 mute off | 62
`k50` | Volume | 00–64 | 62
`k90` | OsdLock | 00 off, 01 on | 62
`k91` | RemoteLock | 00 off, 01 on | 62

### BD430/BD450/BD460 command reference

All rows use the `bd430` codec at 19200 baud. Each command ends in CR and has no Set ID. `A` commands reply `-` CR and `AW` commands reply `000` CR. NG is `?` CR.

Command | API | Viewer page
---|---|---
`A00` | `Command::PowerOn` | 66
`A01` | `Command::PowerOffNow` | 66
`A02` | `Command::PowerOff` | 66
`A05` | `Command::Rgb1` | 67
`A06` | `Command::Rgb2` | 67
`A07` | `Command::Component` | 67
`A33` | `Command::Video` | 67
`A34` | `Command::SVideo` | 67
`A36` | `Command::Hdmi` | 67
`AW TERMINAL COMPUTER` | `Command::Rgb2Input` | 67
`AW TERMINAL MONITOR` | `Command::Rgb2Output` | 67
`A8E` | `Command::KeystoneUp` | 68
`A8F` | `Command::KeystoneDown` | 68
`A1C` | `Command::MenuOn` | 68
`A1D` | `Command::MenuOff` | 68
`AR1` | `read_input`, replies 1 HDMI, 2 RGB1, 3 RGB2, 4 Component, 5 S-Video, 6 Video | 68
`AW AUTOSETUP START` | `Command::AutoSetup` | 68
`A43` | `Command::StillOn` | 68
`A44` | `Command::StillOff` | 69
`A0D` | `Command::BlankOn` | 69
`A0E` | `Command::BlankOff` | 69
`A8A` | `Command::Timer`, cycles start, stop, off | 69
`A0B` | `Command::MuteOn` | 69
`A0C` | `Command::MuteOff` | 69
`AW LAMPMODE NORMAL` | `Command::LampNormal` | 69
`AW LAMPMODE ECO` | `Command::LampEco` | 70
`A30` | `Command::ZoomIn` | 70
`A31` | `Command::ZoomOut` | 70
`A09` | `Command::VolumeUp` | 70
`A0A` | `Command::VolumeDown` | 70
`AW SCREEN WIDE` | `Command::Wide`, 16:9 | 70
`AW SCREEN FULL` | `Command::FourThree`, 4:3 | 70
`AW SCREEN NORMAL` | `Command::Normal` | 71
`AW SCREEN CUSTOM` | `Command::Custom` | 71
`A19` | `Command::Dynamic` | 71
`A11` | `Command::Standard` | 71
`A12` | `Command::Cinema` | 71
`A39` | `Command::Colorboard` | 71
`A3A` | `Command::Right` | 71
`A3B` | `Command::Left`, list only | 66
`A3C` | `Command::Up` | 72
`A3D` | `Command::Down` | 72
`A3F` | `Command::Select` | 72
`AW SCREEN 1610FULL` | `Command::Full`, BD460 only | 72
`AW SCREEN NATURAL WIDE` | `Command::NaturalWide`, BD460 only | 72
`#!` | `CANCEL_TIMEOUT`, no documented reply | 66

### LAN command reference

All rows use [LG US OLED55/65 B6P, C6P and E6P Safety and Reference MFL69383602](https://gscs-b2c.lge.com/open/downloadFile?fileId=hPCUlsaxt7sp7IAhH8RvA), Network IP Control pp.13–16. The same manual gives the serial command list on section pp.5–12.

Command | API variant | Section page
---|---|---
`POWER` | PowerOff | 14
`ASPECT_RATIO` | Ratio | 14
`SCREEN_MUTE` | ScreenMute | 14
`VOLUME_MUTE` | AudioMute | 14
`VOLUME_CONTROL` | Volume | 14
`PICTURE_CONTRAST` | Contrast | 14
`PICTURE_BRIGHTNESS` | Brightness | 14
`PICTURE_COLOUR` | Color | 14
`PICTURE_TINT` | Tint | 14
`PICTURE_SHARPNESS` | Sharpness | 14
`OSD_SELECT` | Osd | 14
`REMOTECONTROLER_LOCK` | Lock | 14
`AUDIO_BALANCE` | Balance | 14
`PICTURE_COLOUR_TEMPERATURE` | Temperature | 14
`AUDIO_EQUALIZER` | Equalizer | 14
`ENERGY_SAVING` | Saving | 14
`CHANNEL_SETTING_ATSC_ATV` | Analog | 14
`CHANNEL_SETTING_ATSC_DTV` | CableMajor | 14
`CHANNEL_SETTING_ATSC_DTV` | Digital | 14
`CHANNEL_ADD_DELETE` | ChannelAdd | 14
`KEY_ACTION` | Press | 15
`PICTURE_BACKLIGHT` | Backlight | 15
`INPUT_SELECT` | Select | 15
`PICTURE_3D` | ThreeDOff | 15
`PICTURE_3D` | ToTwoD | 15
`PICTURE_3D` | ToThreeD | 15
`PICTURE_3D` | ThreeD | 15
`PICTURE_3D_EXTENSION` | PictureCorrection | 16
`PICTURE_3D_EXTENSION` | ColorCorrection | 16
`PICTURE_3D_EXTENSION` | Sound | 16
`PICTURE_3D_EXTENSION` | Normal | 16
`PICTURE_3D_EXTENSION` | Depth | 16
`PICTURE_3D_EXTENSION` | Viewpoint | 16
`PICTURE_3D_EXTENSION` | Genre | 16

## Digital Signage webOS 6.0 and 6.1

The `six` profile follows the [LG 110UM5K-B User Guide](https://cdn.assetserver.net/_assets/lg/pdf/110um5kb-use.pdf), pp.87–123. The [WP600-B guide](https://cdn.assetserver.net/_assets/lg/pdf/wp600b-manual.pdf) and [earlier 6.0 guide](https://cdn.cs.1worldsync.com/16/28/16286124-e93f-4603-b62f-894973d634d6.pdf) are separate revisions. Check support before sending commands. Set IDs run from 1 to 1000 (p.96). Screen Share Lock changes restart the display. SI App E8 is write-only. Deep Color has two definitions on pp.117 and 122. Only 8K models support resolution 02.

The command numbers are shared through 113 in the earlier 6.0 guide and through 129 in the WP600-B manual. For corresponding pages in the table below, subtract five for early 6.0 and two for WP600-B printed pages. Use the following narrower records where indicated.

Guide | Code | Record and documented difference | Printed page
---|---|---|---
Earlier 6.0 | `xb` | `six_early::Input` omits USB-C C5/D5, SI App E8 and SDI F0–F9 | 92
Earlier 6.0 | `xc` | `six_early::MultiScreen` omits F0–F3 | 104
Earlier 6.0 | `sn B1` | `six_early::InputManager` omits HDMI4 | 113
WP600-B | `xb` | `wp600::Input` omits C5/D5. Use `six::SiApp` for E8 writes | 95
WP600-B | `sn B1` | Both versions, HDMI4 only in command 124 | 116, 120

Earlier 6.0 p.91 states 1000 but prints FF as the upper hexadecimal ID. Use IDs 1–255 for that guide, including shared records. The WP600-B guide p.94 explicitly gives 3E8. The 110UM5K-B and WP600-B input tables exclude F1 in xb but include F1 in xc. For SI server configuration, the p.123 transmission diagram joins the data fields while the IP, port and FQDN examples separate them. The writer follows the examples and the ACK parser follows the packed diagram.

Timers support 16 or 21 slots depending on model. The day table starts at 02 despite a heading starting at 01. Cinema LED 2K position has a conflicting upper offset (+222 versus +111), so the API exposes the wire index. The FQDN length field starts at 01 despite a parenthetical zero. Use 1–64 bytes in the documented range 21–FE. The guide calls this ASCII despite allowing bytes above 7F.

Code | Operation | Guide page
---|---|---:
`jq` | BrightnessControl | 97
`ka` | Power | 97
`kc` | Aspect | 97
`xb` | Input | 97
`xb` | SiApp | 97
`dx` | PictureMode | 98
`kg` | Contrast | 98
`kh` | Brightness | 98
`ki` | Color | 98
`kk` | Sharpness | 98
`dy` | SoundMode | 99
`ke` | AudioEnabled | 99
`kf` | Volume | 99
`kj` | Tint | 99
`kt` | Balance | 99
`xu` | ColorTemperature | 99
`fa` | ClockMode | 100
`fa` | Date | 100
`fg` | NoSignalPowerOff | 100
`fi` | Language | 100
`fx` | Time | 100
`mn` | NoIrPowerOff | 100
`dl` | Elapsed | 101, ls75 66, se3 81, lv35 63
`dn` | Temperature | 101
`fk` | Reset | 101
`fy` | Serial number | 101, ls75 66, se3 81, lv35 63
`mc` | Key | 101
`fz` | Software version | 101, ls75 66, se3 81, lv35 63
`jm` | RedGain | 102
`jn` | GreenGain | 102
`jo` | BlueGain | 102
`sx` | RedOffset | 102
`sy` | GreenOffset | 102
`sz` | BlueOffset | 102
`dd` | TileMode | 103
`di` | TileId | 103
`dj` | NaturalMode | 103
`dz` | TileStatus | 103
`kd` | ScreenOff | 103
`mg` | Backlight | 103
`fh` | PowerOnDelay | 104
`fj` | Dpm | 104
`km` | KeyLock | 104
`mi` | FailOver | 104
`mj` | Priorities | 104
`sv 02` | Signal | 105
`sv 03` | PowerStatus | 105
`sv 07` | TemperatureSensors | 105
`sv 09` | Fan speeds | 105
`sv 10` | ScreenFault | 105
`sv 16` | Humidity | 105
`sv 17` | Illumination | 105
`sv 18` | Orientation | 105
`to` | LocalLock | 105
`tp` | RemoteLock | 105
`jp` | Ism | 106
`sd` | DaylightEnd | 106
`sd` | DaylightOff | 106
`sd` | DaylightSaving | 106
`sd` | DaylightStart | 106
`sn 0C` | PmMode | 106
`fw` | WakeOnLan | 107
`sn 80` | IP mode | 107
`sn 81` | DNS | 107
`sn 82` | ApplyNetwork | 107
`sn 82` | Current network | 107
`th` | OsdRotation | 107
`tr` | PowerOnStatus | 107
`sm` | BrightnessScheduling | 108
`sn 16` | TimeSync | 108
`sn 84` | LanChain | 108
`sn 85` | ContentRotation | 108
`sn 88` | Beacon | 108
`tg` | ContentSync | 108
`ss` | BrightnessSchedule | 109
`xc` | MultiScreen | 109
`kl` | Osd | 110
`kx` | Freeze | 110
`sn 0D` | AlwaysOff | 110
`sn 90` | WirelessWake | 110
`sn 99` | HdmiIt | 110
`xd` | PaneAspect | 110
`xe` | PaneBlank | 110
`sn 9B` | Holiday | 111
`sn 9B` | SingleHoliday | 111
`sn 9C` | Upnp | 112
`sn 9D` | DashboardLock | 112
`sn 9E` | UsbLock | 112
`sn 9F` | WifiLock | 112
`sn A0` | ScreenShareLock | 112
`sn A1` | AutoBackup | 113
`sn A1` | StorageBackup | 113
`sn A2` | AnalogAudio | 113
`sn A3` | BootLogo | 113
`sn A4` | SoftAp | 113
`dw` | FanStatus | 114
`sn 0B` | DpmWake | 114
`sn A5` | NaturalSize | 114
`sn A8` | Play | 114
`sn A9` | NoSignalImage | 114
`sn AA` | AudioOut | 114
`fd` | TimerOn | 115
`sn 52` | ApplyAll | 115
`fe` | TimerOff | 116
`sn 76` | Multichannel | 116
`sn B8` | LCIN008 power and brightness | 116
`sn CB` | Transfer | 116
`jx` | Set ID | 117
`sn AD` | Gamma | 117
`sn AE` | BlackLevel | 117
`sn AF` | DeepColor | 117
`sn B0` | SyncMode | 117
`sn 87` | ScanInversion | 118
`sn 8B` | PcPower | 118
`sn B1` | BaseInputManager (96), InputManager with HDMI4 (124) | 118, 122
`sn B7` | FrameControl | 118
`sn BE` | AutoPictureLevel | 118
`sn C1` | LocalDimming | 118
`mu` | BrightnessReading | 119
`sn C2` | Stereo | 119
`sn C4` | HdrPicture | 119
`sn C5` | ToneMapping | 119
`sn C6` | DimmingLevel | 119
`tz` | ScreenFaultDetection | 119
`sn 0E` | QuickStart | 120
`sn A7` | Password | 120
`sn AB` | BrightnessRange | 120
`sn C3` | UsbToHdBaseT | 120
`sn C7` | Quiet | 120
`sn D6` | Calibration | 120
`sn E7` | Vectorscope | 120
`sn E8` | Waveform | 121
`sn E9` | FalseColor | 121
`sn EA` | ZebraLevel | 121
`sn EB` | ColorLevel | 121
`sn EC` | SignalFormat | 121
`sn ED` | HdrEotf | 121
`sn EE` | Phase shift | 121
`sn 55` | SmartBrightness | 122
`sn 8D` | MacroPreset | 122
`sn AF` | DeepColor8k | 122
`sn DC` | GenLock | 122
`sn 8E` | Douser | 123
`sn 8F` | Cinema LED video position | 123
`sn CA` | SI server selectors 01–09 | 123

## Hospitality and TV-Link Tuner

Use pass-through mode for US770H (206-4356 pp.7,112). DB9 pin 1 carries 3.5 V and pin 4 carries IR. The 75-inch variant uses a 3.5 mm jack. For LN766A/F see 206-4392 pp.7,67,136–137. Installer item 030 controls availability. Use `ln766::lan(stream, id, menu)` with a caller-established connection and caller-selected port. The LAN profile uses zero for inapplicable baud. LG directs installers to request LAN details and restricts MPI documentation. No port or encapsulation is inferred. [UR567H setup guide 206-4384 Rev D p.6](https://www.lg.com/us/business/download/resources/CT00001837/206-4384_UR567H_Comm_Mode_Setup_Rev_D%5B20250225_224131%5D.pdf) mentions both serial and LAN TLT without defining a port.

Profile | LG guide and command pages | Set ID
---|---|---
`us770` | [US770H 206-4356](https://www.lg.com/us/business/download/resources/CT00001837/206-4356_US770H_Comm_Mode_Setup_Rev_D%5B20210319_023145%5D.pdf) pp.112–119 | 1–99
`ln766` | [LN766A/F 206-4392](https://media.us.lg.com/m/398e0051cb0651f0/original/206-4392_LN766A_F_Comm_Mode_Setup_Rev_B.pdf) pp.136–143 | 1–1000
`lt` | [LT340H MFL71382507](https://inquirecontent2.ingrammicro.com/User-Manual/1070202649.pdf) pp.22–34 | 1–99
`lt` | [LT560H/570H MFL71382508](https://inquirecontent2.ingrammicro.com/User-Manual/1070202623.pdf) pp.22–34 | 1–99
`ut` | [UT570H/770H MFL71382512](https://inquirecontent2.ingrammicro.com/User-Manual/1072743913.pdf) pp.23–35 | 1–99
`un` | [UN560H/570H MFL71998202](https://content.etilize.com/User-Manual/1077421599.pdf) pp.24–35 | 1–1000
`ur` | [UR567H/577H MFL71855102](https://inquirecontent2.ingrammicro.com/User-Manual/1072743907.pdf) pp.25–35 | 1–99

Command | Operation | us770 | ln766 | lt | ut | un | ur
---|---|---|---|---|---|---|---
`jq` | EnergySaving | — | — | 30 | — | 31 | 32
`ju` | AutoConfigure | — | — | 34 | — | 31 | 32
`jv` | Equalizer | 116 | 140 | 30 | 32 | 31 | 32
`ka` | Power | 115 | 138 | 28 | 30 | 28 | 30
`kc` | Aspect | 115 | 138 | 28 | 30 | 28 | 30
`kd` | ScreenMute | 115 | 138 | 28 | 30 | 29 | 30
`ke` | AudioEnabled | 115 | 139 | 28 | 30 | 29 | 30
`kf` | Volume | 115 | 139 | 28 | 30 | 29 | 30
`kg` | Contrast | 115 | 139 | 29 | 30 | 29 | 31
`kh` | Brightness | 116 | 139 | 29 | 31 | 29 | 31
`ki` | Color | 116 | 139 | 29 | 31 | 29 | 31
`kj` | Tint | 116 | 139 | 29 | 31 | 30 | 31
`kk` | Sharpness | 116 | 139 | 29 | 31 | 30 | 31
`kl` | Osd | 116 | 139 | 29 | 31 | 30 | 31
`km` | RemoteLock | 116 | 139 | 29 | 31 | 30 | 31
`kr` | Treble | — | — | 30 | — | — | —
`ks` | Bass | — | — | 30 | — | — | —
`kt` | Balance | 116 | 140 | 30 | 32 | 30 | 32
`ma` | Tune | 117 | 140 | 31 | 32 | 32 | 33
`ma` | TuneMajorMinor | — | — | 32 | 33 | — | —
`mb` | ChannelAdd | 117 | 141 | 33 | 35 | 32 | 33
`mc` | Key | 119 | 143 | 22–23 | 23–24 | 24 | 25
`md` | BlockAtsc | — | 141–142 | — | — | 33 | 34
`mg` | Backlight | 118 | 141 | 33 | 35 | 32 | 33
`mi` | FailOver | — | — | — | — | 34 | 35
`mj` | Priorities | — | — | — | — | 34 | 35
`sn A8` | Play | — | — | — | — | 35 | 35
`xb` | Input | 118 | 141 | 34 | 35 | 33 | 34
`xu` | ColorTemperature | 116 | 140 | 30 | 32 | 30 | 32

The UR guide shows a five-byte md reply for a seven-byte request, while UN shows all seven. UR lists only 00–04 in the detailed energy-saving table. Installer key layouts and input availability vary. LT and UT combine the two printed key tables. The setup guides below describe separate TLT or TLM interfaces. Use their own installer tables and key codes.

### Additional commercial setup guides

All use 9600 baud. The table gives printed page numbers. LT560H, LT570H, UV770H and UU770H use the smaller key and cable-band sets. UR770H adds channel blocking. UN560H permits 4-way zoom (05) and both serial and LAN TLT depending on menu item 030 (pp.43,91). Its ID limit is 1000. The other six stop at 99. For one-part cable 66 the earlier guides omit it from the physical-channel footnote but the selector description says to omit the physical number. Use zero.

Profile | LG guide | Pages
---|---|---
`lt_tlt` | [LG LT570H Commercial Mode Setup Guide 206-4340](https://www.lg.com/us/business/download/resources/CT00001837/206-4340_LT570H_Comm_Mode_Setup_Rev_A%5B20190801_064447%5D.pdf) | 76–82
`lt_tlt` | [LG LT560H Commercial Mode Setup Guide 206-4339](https://www.lg.com/us/business/download/resources/CT00001837/206-4339_LT560H_Comm_Mode_Setup_Rev_B%5B20200818_004253%5D.pdf) | 70–76
`lt_tlt` | [LG UV770H Commercial Mode Setup Guide 206-4323](https://www.lg.com/us/business/download/resources/BT00001837/206-4323_UV770H_Comm_Mode_Setup_Rev_D.pdf) | 92–98
`lt_tlt` | [LG UU770H Commercial Mode Setup Guide 206-4333](https://cdn.cs.1worldsync.com/6d/c4/6dc4eb77-0ba5-4503-816c-fbe97170e484.pdf) | 102–108
`ur770` | [LG UR770H Commercial Mode Setup Guide 206-4376](https://www.lg.com/us/business/download/resources/CT00001837/206-4376_UR770H_Comm_Mode_Setup_Rev_A%5B20210825_033706%5D.pdf) | 111–118
`un560_tlt` | [LG UN560H Commercial Mode Setup Guide 206-4402](https://media.us.lg.com/m/31ef13976f7c206e/original/206-4402_UN560H_Comm_Mode_Setup_Rev_B.pdf) | 91–98
`ut770_tlt` | [LG UT770H Commercial Mode Setup Guide 206-4346](https://www.fullcompass.com/common/files/61736-55UT770HSetupGuide.pdf) | 109–116

Code | LT570H | LT560H | UV770H | UU770H | UR770H | UN560H | UT770H
---|---|---|---|---|---|--- | ---
`ka` | 78 | 72 | 94 | 104 | 113 | 93 | 112
`kc` | 78 | 72 | 94 | 105 | 113 | 93 | 112
`kd` | 78 | 72 | 94 | 105 | 113 | 93 | 112
`ke` | 78 | 72 | 94 | 105 | 114 | 94 | 112
`kf` | 79 | 73 | 94 | 105 | 114 | 94 | 112
`kg` | 79 | 73 | 94 | 105 | 114 | 94 | 112
`kh` | 79 | 73 | 95 | 105 | 114 | 94 | 113
`ki` | 79 | 73 | 95 | 105 | 114 | 94 | 113
`kj` | 79 | 73 | 95 | 105 | 114 | 94 | 113
`kk` | 79 | 73 | 95 | 106 | 114 | 94 | 113
`kl` | 79 | 73 | 95 | 106 | 114 | 94 | 113
`km` | 79 | 73 | 95 | 106 | 114 | 94 | 113
`kt` | 79 | 73 | 95 | 106 | 115 | 95 | 113
`xu` | 80 | 74 | 95 | 106 | 115 | 95 | 113
`jv` | 80 | 74 | 96 | 106 | 115 | 95 | 113
`ma` | 80 | 74 | 96 | 106 | 115 | 95 | 114
`mb` | 81 | 75 | 97 | 107 | 116 | 96 | 114
`mc` | 82 | 76 | 98 | 108 | 118 | 98 | 116
`mg` | 81 | 75 | 97 | 107 | 116 | 96 | 115
`xb` | 81 | 75 | 97 | 107 | 116 | 96 | 115
`md` | — | — | — | — | 116 | 96 | —

The [LV570H setup guide 206-4317](https://gscs-b2c.lge.com/open/downloadFile?fileId=hcL6Y5lymW1xarG126gcg) discusses TV-LINK CFG on p.58. No TLT table was located there. No complete command tables were verified for setup guides 206-4394 or 206-4278.

## Additional network coverage

The 9761 Telnet table above also appears in [LG LH570/5700 MFL69272417 PDF pp.29–32](https://images.webfronts.com/cache/rdumkfaukpfc.pdf) and [External Control Device Setup pp.13–16](https://www.proaudioinc.com/Dealer_Area/RS232C_EN_160526.pdf). For Wake on LAN, enable Mobile TV On under Settings → General in the former and directly under Settings in the latter. The guides refer users to a WOL app. The [signage guide](https://cdn.assetserver.net/_assets/lg/pdf/110um5kb-use.pdf) covers wired and wireless activation on pp.38,107,110. Supply a WOL sender separately. These sources do not define its packet layout or destination port.

### NetCast 3.0 (2012) and 4.0 (2013)

All rows cite [LG UDAP 2.0 Specifications for Second Screen TV and Companion Apps](https://webostv.developer.lge.com/assets/netcast/NetCast-UDAP.pdf), applicability p.1. Use `udap` with your UDP and HTTP clients. Check the discovery location against the sender before retrieving it. Use the advertised port (8080 in LG’s examples), verify service support, and keep pairing bodies private. HTTP status 200 acknowledges a command. An app operation may report its result later by event.

Service | API | Pages
---|---|---
Discovery | M-SEARCH, B-SEARCH, LOCATION | 7–11
Description | device model, HTTP port, service API lists | 12–17
Pairing | showKey, hello, byebye, update | 19–24
HTTP | command, event, data and HTTP status | 25–31
netrcu | HandleKeyInput, decimal keys 1–15, 20–52, 400–417 | 42, 74–76
netrcu | HandleTouchMove, HandleTouchClick, HandleTouchWheel | 43–44
netrcu | HandleChannelChange | 45
netrcu | CursorVisible, ChannelChanged, CallStateChanged, DragMode, 3DMode | 46–50
netrcu | cur_channel, channel_list, context_ui, volume_info, screen_image, is_3d | 50–54
smartText | KeyboardVisible, TextEdited | 55–58
mobilehome | AppExecute, AppTerminate | 62–63
mobilehome | Mobilehome_App_Errstate, Mobilehome_App_Change | 63–64
mobilehome | applist_get, appnum_get, appicon_get | 65–67
AppToApp | run, term, send, event/0/send | 69–71
AppToApp | application ID by name, status | 72–73

```rust
use lg_rs::udap::{Command, Key, Query};
let volume = Query::Volume.request()?;
assert_eq!(volume.path, "/udap/api/data?target=volume_info");
let up = Command::Key(Key::try_from(24)?).request();
assert_eq!(up.path, "/udap/api/command");
# Ok::<(), lg_rs::Error>(())
```

Page 30 illustrates an event with a command URL. The codec uses the event endpoint on p.45. Page 64 gives Delete in the table and remove in the XML. The parser accepts both. Pages 70–73 describe eight-byte app IDs but give a shorter example, so hexadecimal strings retain their original width. Channel and app rows preserve XML field names. Use `Channel::try_from` or `App::try_from` on a returned row and `Input::try_from` on ChannelChanged fields. Use `Pairing::hello` to validate a six-digit key including leading zeroes (p.19). UDP sockets, HTTP sessions, callback hosting and persistent connection timing belong to the caller.

### Missing network specifications

No published LG command table was verified for encrypted IP Control. The signage SNMP control objects define names and access, not value formats, apart from power off. The [6.x guide](https://cdn.assetserver.net/_assets/lg/pdf/110um5kb-use.pdf) lists SNMP 2.0 on p.23 and Crestron Connected on pp.50–51 (V1 default port 41794 and IP ID 3–254). It does not define Crestron messages.

## Additional owner’s manuals

These are command indexes for related profiles, not automatic model selections. Each column gives the reference-list PDF page for that code. A dash means the list omits it. All five lists specify 9600 baud. Options marked as model dependent in the manuals still require a capability check.

Series | LG owner’s manual and PDF pages | Related profile
---|---|---
UT | [UT661H/665H/761H](https://www.laptopsdirect.co.uk/PDFs/49UT761H_UserManual1.PDF) pp.34–40 | `tv`
BX/CX | [OLED48CX and BX/CX MFL71439232](https://pdf.lowes.com/productdocuments/f78ec79b-877a-4dd9-a2d2-c757ae6e0622/42182949.pdf) pp.25–32 | `tv`
LD/LE | [European LD/LE LCD and LED LCD TV](https://images10.newegg.com/User-Manual/User_Manual_89-005-243.pdf) pp.199–203 | `lk`
LN57 | [LN57 MFL67706422](https://ollitest.gmu.edu/olliav/lg60ln5710_om_mfl67706422_08.pdf) pp.57–64 | `ln`
PM | [PM47/67/68/97 MFL67377807](https://drv.dns-shop.ru/bios/T/televizor-plazmennyj-50-127-sm-lg-50pm970s_instrukcia.pdf) pp.129–139 | `lw`

Command | Operation | UT | BX/CX | LD/LE | LN57 | PM
---|---|---|---|---|---|---
`ka` | Power | 34 | 25 | 199 | 57 | 133
`kc` | Aspect | 34 | 25 | 199 | 57 | 133
`kd` | Screen mute | 34 | 25 | 199 | 57 | 133
`ke` | Volume mute | 34 | 25 | 199 | 57 | 133
`kf` | Volume | 34 | 25 | 199 | 57 | 133
`kg` | Contrast | 34 | 25 | 199 | 57 | 133
`kh` | Brightness | 34 | 25 | 199 | 57 | 133
`ki` | Color | 34 | 25 | 199 | 57 | 133
`kj` | Tint | 34 | 25 | 199 | 57 | 133
`kk` | Sharpness | 34 | 25 | 199 | 57 | 133
`kl` | OSD | 34 | 25 | 199 | 57 | 133
`km` | Remote lock | 34 | 25 | 199 | 57 | 133
`kr` | Treble | — | 25 | 199 | 57 | —
`ks` | Bass | — | 25 | 199 | 57 | —
`kt` | Balance | 34 | 25 | 199 | 57 | 133
`xu` | Color temperature | 34 | 25 | 199 | 57 | 133
`jp` | ISM | — | 25 | — | 57 | 133
`jv` | Equalizer | 34 | 25 | — | 57 | —
`jq` | Energy saving | 34 | 25 | 199 | 57 | 133
`ju` | Auto configuration | 34 | 25 | 199 | 57 | 133
`ma` | Tune | 34 | 25 | 199 | 57 | 133
`mb` | Channel add/skip | 34 | 25 | 199 | 57 | 133
`mc` | Key | 34 | 25 | 199 | 57 | 133
`mg` | Backlight | 34 | 25 | 199 | 57 | —
`xb` | Input | 34 | 25 | 199 | 57 | 133
`xt` | 3D | — | 25 | — | 57 | 133
`xv` | Extended 3D | — | 25 | — | 57 | 133

- UT p.35 restricts aspect to 01/02/06/09. LD/LE p.199 lists sharpness through 64. The other four lists stop at 32.
- LN57 p.59 includes a conditional power-on value. The narrower `ln` power API does not expose that write. USB serial standby limits still apply.
- PM p.136 lists ISM 02/08/20. Page 139 lists extended 3D options 00/01/02/07/09 and an ACK without an address. Do not assume the LW extended options apply. The generic BX/CX table includes 3D only for models supporting it.

### US 2015 external control supplements

The following LG owner’s manuals include the 27-entry External Control Device Setup list. The pages below locate the details for the existing `tv` commands. Plasma-only ISM and optional 3D, backlight and input features are conditional. A shared list does not establish hardware support.

Command | [UF8500 MFL68741503](https://gscs-b2c.lge.com/open/downloadFile?fileId=41AXDlbXszoaN8an5GgWA) | [LF6100 MFL68680205](https://gscs-b2c.lge.com/open/downloadFile?fileId=rj60fW2RZhERpYwXpR8lhw) | [EF9500 MFL68680222](https://gscs-b2c.lge.com/open/downloadFile?fileId=iPz4y67uEpuS96k1Pag) | [LX770H MFL68925832](https://gscs-b2c.lge.com/open/downloadFile?fileId=HIyit6Y59ismQFsTgueBOg)
---|---|---|---|---
List and protocol | 31–32 | 21–22 | 45–46 | 29–30
`ka` | 33 | 23 | 47 | 31
`kc` | 33 | 23 | 47 | 31
`kd` | 33 | 23 | 47 | 31
`ke` | 33 | 23 | 47 | 31
`kf` | 33 | 23 | 47 | 31
`kg` | 33 | 23 | 47 | 31
`kh` | 33 | 23 | 47 | 31
`ki` | 33 | 23 | 47 | 31
`kj` | 34 | 24 | 48 | 32
`kk` | 34 | 24 | 48 | 32
`kl` | 34 | 24 | 48 | 32
`km` | 34 | 24 | 48 | 32
`kr` | 34 | 24 | 48 | 32
`ks` | 34 | 24 | 48 | 32
`kt` | 34 | 24 | 48 | 32
`xu` | 34 | 24 | 48 | 32
`jp` | 34 | 24 | 48 | 32
`jv` | 34 | 24 | 48 | 32
`jq` | 35 | 25 | 49 | 33
`ma` | 35–36 | 25–26 | 49–50 | 33–34
`mb` | 36 | 26 | 50 | 34
`mc` | 36 | 26 | 50 | 34
`mg` | 36 | 26 | 50 | 34
`xb` | 37 | 27 | 51 | 35
`xt` | 37 | 27 | 51 | 35
`xv` | 37 | 27 | 51 | 35
`ju` | 38 | 28 | 52 | 36

LX770H PDF p.36 covers auto configuration. Neither this supplement nor the [LX770H Commercial Mode Setup Guide 206-4279 Rev D, PDF p.56](https://gscs-b2c.lge.com/open/downloadFile?fileId=h2g8DIUTSUAedLQv91ROSA) establishes a Telnet endpoint. The latter documents wired Wake Up Frame and Magic Packet settings under Network → Wake On LAN, with Disabled, Update and Power On options. It gives no packet layout or destination port.


### Unverified families and missing command tables

No LG command table or reliable model mapping was located for these families in the reviewed sources. Absence here does not establish lack of support.

- Signage webOS 1.0, 4.1, 6.2, 6.3 and 8.x. Model mapping remains open for 55LV55A, 55LV75A, 47WX50MF, 72WS70/WT, 47LS33A/53A, 42WL10/47WL30, 49XS2B, 55XE4F, 55VL5F, 55SVH7F, 55XS4J, MAGNIT and One:Quick.
- TV series LG90, LH90, LX9500, LM and LB, plus UF, EF and LF variants outside the indexed profiles. The external control supplements for 26–47LH200C (MFL62194604) and US LD/LE/LX6500 (MFL62882705) on CD remain unverified.
- Monitors M5500C and 60PM1M. Projectors BU50NST, HU810P and HU85LA, the PF/PA/PH Minibeam series and the BX/BS/BD series from 2009–2015 other than `bg630` and `bd430`. The manualsdir HX300G/HX301G, HS101 and HS102G/HS102 manuals contain no RS-232C section. A BX503B table was only found in a partial ManualOwl text view. The manualsdir [RD-JT50/52](https://www.manualsdir.com/manuals/166790/lg-rdjt52-1024x768-xga-rdjt50-1024x768-xga.html?page=8) (viewer pp.8, 16–17, 33) and [RD-JT40/41](https://www.manualsdir.com/manuals/169240/lg-rd-jt41-800x600-svga-rd-jt40-1024x768-xga.html?page=8) (viewer pp.8, 14, 28) manuals show an RS-232C control port (9-pin) but give no communication parameters, protocol or command table. The [RD-JT30/31](https://www.manualsdir.com/manuals/165934/lg-rd-jt30-rd-jt31.html) and [RD-JT91/92](https://www.manualsdir.com/manuals/166791/lg-rd-jt91-rd-jt92.html) manuals do not mention RS-232C.
- LG90 PDF p.136 restricts jp and jq to plasma, as does LX9500 p.186 for jp. These LCD profiles omit those entries. LD420 p.155 omits xb 01 and 41.
- TV series LM, LB, UF, EF and LF outside the indexed profiles. The external control supplements for 26–47LH200C (MFL62194604) on CD remain unverified. For US LD/LE/LX6500 the full SAC34134203 manual supplies the table independently of the MFL62882705 CD.
- Current LG projectors whose LG owner’s manuals have no RS-232C command table (checked: lg.com/ca_en, /uk and /au support downloads on gscs-b2c, lg.com/us business resources via the Wayback Machine, retailer PDF mirrors): CineBeam HU85LA/HU85LS (SAC37813543), HU85LG (SAC37813547), HU70LA/HU70LAB (SAC37813551 and the current revision), HU80KA (SAC37034698), HU915QB/HU915QE, HU710PB, HF85LA (SAC37813507), HF85JA (SAC37034676), HF65LA (SAC37813512) and HF60LS/HF60LSR (SAC37813515). The HU85LS spec sheet lists IP control but no RS-232C, and its manual has no control protocol. MiniBeam PF50KA (SAC37034696), PF1000U (SAC37034605), PF1500 (SAC37034604), PF1500G (SAC37034626), PF85U, PF610P, PF510Q, PH550 (SAC37034606), PH550G, PH450UG (SAC37034602), PH510P (SAC37813581), PH30N (SAC37813559), PH30JG (SAC37034683), PH300, PA1000, PA70G, PA75U, PB60G, PW800 and PW600G/PW800G do not mention RS-232C. No LG manual was found for HF80LA, PA77U, PF80G, PF1000UW, PF1000UG or PH450U; the PH450U spec sheet lists no RS-232C.
- Monitors M5500C and 60PM1M. LG’s own M5500C-BA owner’s manual ([gscs KROWM000127346](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000127346.pdf), also lgsolutions.com `M5500C.pdf` via the Wayback Machine) shows RS-232C ports and a Set ID menu but no protocol or command table. Its FCC exhibit (BEJM5500C) is only served behind bot checks, and the M5201C, M4720C/M5520C, M4200C and M3202C/M3702C manuals do not list M5500C. No manual listing 60PM1M was found: the U514A manual (LG lgcommercial.com `42PM1M.pdf`) covers only 42PM1M/42PM3MV/50PM1M, and archive.org, lgcommercial.com, lg.com support (Wayback) and web searches show no 60PM1M document.
- BX/BS series projectors without a located table: BX277 (its FCC user-manual exhibit under BEJBX327JD could not be retrieved), BS275/BX275 (the LG download for both, KROWM000249689, has only a Mini-DIN “RS232C Service Port” and no commands), BX401B and BX403C (no LG, Projector Central, archive.org or FCC copy found). BX503 and BX503B are covered by `bx403b`. Checked without an RS-232C section: DX420/DS420, DX325/DS325, DS375, AF115, CF181D and CF3D (Projector Central and manualsdir), and the AB110/DX130/DS125/DX125 LG CD manual on archive.org. HX300G/HX301G, HS101, HS102G/HS102 and HS200G/HS201G have no RS-232C section in the manualsdir, Projector Central, LG UK/ZA downloads or archive.org copies; nor do HX350T, HW300G/HW301G/HW300T or HW350T (manualsdir, Projector Central). The manualsdir [RD-JT50/52](https://www.manualsdir.com/manuals/166790/lg-rdjt52-1024x768-xga-rdjt50-1024x768-xga.html?page=8) (viewer pp.8, 16–17, 33) and [RD-JT40/41](https://www.manualsdir.com/manuals/169240/lg-rd-jt41-800x600-svga-rd-jt40-1024x768-xga.html?page=8) (viewer pp.8, 14, 28) manuals show an RS-232C control port (9-pin) but give no communication parameters, protocol or command table; the Projector Central RD-JT50/52 user’s guide, the LG ZA and archive.org RD-JT40/41 user guides and the RD-JT40/41 and RD-JT20/21 service manuals add none, and no RD-DX130, RD-DX230 or RD-JX30 manual or separate RS-232C supplement was found. `rdjt90` is a different manual design and is not mapped to them. The [RD-JT30/31](https://www.manualsdir.com/manuals/165934/lg-rd-jt30-rd-jt31.html) and [RD-JT91/92](https://www.manualsdir.com/manuals/166791/lg-rd-jt91-rd-jt92.html) manuals (also on Projector Central) do not mention RS-232C.
