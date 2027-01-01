---
name: PC Power Monitor
description: Struk pemakaian listrik untuk daya PC — paper strip PLN receipt beside a blue-ink chart.
colors:
  paper-bg: "#E9E6DC"
  receipt-paper: "#F7F5EE"
  ink: "#1A1A1A"
  pln-blue: "#0E3A8C"
  pln-blue-deep: "#0A2C6B"
  stamp-red: "#D62828"
  stamp-red-deep: "#8F1B1B"
  warn-bg: "#FFF1D6"
  hairline: "#C9C4B5"
  grid-line: "#D8D3C6"
  muted: "#555555"
  muted-warm: "#6A665B"
  # Dark mode ("struk at night"): same roles, slate paper instead of cream.
  dark-bg: "#12141A"
  dark-paper: "#1C2029"
  dark-ink: "#F0ECE0"
  dark-blue: "#7FB2F0"
  dark-blue-bg: "#142E5E"
  dark-red: "#FF6B5E"
  dark-warn-bg: "#3A2C14"
  dark-hairline: "#343A47"
typography:
  display:
    fontFamily: "Barlow Condensed, sans-serif"
    fontSize: "98px"
    fontWeight: 700
    lineHeight: 1
    letterSpacing: "0em"
  heading:
    fontFamily: "Barlow Condensed, sans-serif"
    fontSize: "22px"
    fontWeight: 600
    lineHeight: 1.1
  receipt-line:
    fontFamily: "Share Tech Mono, monospace"
    fontSize: "11px"
    fontWeight: 400
    lineHeight: 1.4
  label:
    fontFamily: "Share Tech Mono, monospace"
    fontSize: "10px"
    fontWeight: 400
    lineHeight: 1.4
rounded:
  none: "0px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "14px"
  lg: "22px"
  xl: "24px"
components:
  topbar:
    backgroundColor: "{colors.pln-blue}"
    textColor: "{colors.receipt-paper}"
    height: "56px"
    padding: "0 22px"
  receipt-card:
    backgroundColor: "{colors.receipt-paper}"
    textColor: "{colors.ink}"
    padding: "14px 20px 4px 20px"
    width: "392px"
  chart-card:
    backgroundColor: "{colors.receipt-paper}"
    textColor: "{colors.ink}"
    padding: "14px 16px 8px 16px"
  button-primary:
    backgroundColor: "{colors.pln-blue}"
    textColor: "{colors.receipt-paper}"
    padding: "7px 14px"
  button-primary-hover:
    backgroundColor: "{colors.pln-blue-deep}"
  button-danger:
    backgroundColor: "{colors.receipt-paper}"
    textColor: "{colors.stamp-red}"
  button-danger-hover:
    backgroundColor: "{colors.stamp-red}"
    textColor: "{colors.receipt-paper}"
  button-update:
    backgroundColor: "{colors.stamp-red}"
    textColor: "{colors.receipt-paper}"
  warning-box:
    backgroundColor: "{colors.warn-bg}"
    textColor: "{colors.stamp-red-deep}"
    padding: "8px 10px"
  status-pill:
    backgroundColor: "{colors.pln-blue}"
    textColor: "{colors.receipt-paper}"
    padding: "6px 10px"
---

# Design System: PC Power Monitor

## Overview

**Creative North Star: "Struk Token PLN"**

PC Power Monitor reads like a PLN electricity token receipt: a warm paper strip on a desk holding one big live watt numeral and the rupiah total, beside a blue-ink chart card. The category default (dark dashboard with neon accent cards) is refused.

Dark mode (Sistem/Terang/Gelap, default Sistem) keeps every role and layout rule; only the palette swaps to the `dark-*` tokens above. The world comes from the printed receipt people in Indonesia actually hold: blue PLN header band with a red base rule, cream receipt paper with scalloped edges, dashed separators, dotted leaders between labels and values, and stamp-red ink for money and warnings. All surfaces are square-cornered; depth is one paper shadow, never glow.

**Key Characteristics:**
- Warm desk ground `#E9E6DC` with cream receipt cards `#F7F5EE`
- PLN blue `#0E3A8C` for header, chart ink, headings; stamp red `#D62828` for rupiah, warnings, average line
- Two families: Barlow Condensed for numerals and headings, Share Tech Mono for receipt lines and labels
- Signature move: scalloped receipt strip with 98px watt numeral and dotted-leader breakdown

## Colors

Restrained warm paper neutrals plus two ink colors doing real jobs.

### Primary
- **PLN Blue** (#0E3A8C): top bar, chart line and area, section headings, primary buttons, active tab, focus border.
- **PLN Blue Deep** (#0A2C6B): primary button hover.

### Tertiary
- **Stamp Red** (#D62828): rupiah figures, average line and latest dot, warning box border, update/danger accents, red 4px rule under top bar.
- **Stamp Red Deep** (#8F1B1B): warning box text and danger hover.

### Neutral
- **Warm Desk** (#E9E6DC): app background behind cards and scallop notches.
- **Receipt Paper** (#F7F5EE): all cards, top-bar text, primary button text.
- **Ink** (#1A1A1A): watt numeral, labels, body values.
- **Hairline** (#C9C4B5): card borders, input borders.
- **Grid Line** (#D8D3C6): chart horizontal grid.
- **Warn Tint** (#FFF1D6): LHM estimation warning box background.
- **Muted** (#555555) / **Muted Warm** (#6A665B): secondary labels, footer, captions.

## Typography

**Display / Heading Font:** Barlow Condensed (embedded SemiBold + Bold) — condensed numerals carry the receipt feel and keep the 98px watt readable.
**Receipt / Label Font:** Share Tech Mono (embedded Regular) — monospaced receipt lines, dotted-leader labels, tabs, buttons, table rows.

### Hierarchy
- **Display** (Bold, 98px, line-height 1): live watt numeral and unit; 24–26px for rupiah line, card titles, section headings.
- **Heading** (SemiBold, 16–18px): receipt line values, totals, history cost.
- **Receipt line** (Regular, 10–12px): breakdown labels, table cells, settings labels.
- **Label** (Regular, 9–10px): captions, card eyebrows, footer, button text (uppercase).

## Layout

Single 1100×760 window (min 880×600). 56px blue top bar with 4px red base rule; 22px horizontal page padding; 16px gap between a fixed 392px receipt column and a fluid right column. Right column stacks chart card (fills height), daily history card (3 rows), and three equal summary cards (Hari Ini, Bulan Ini, Puncak). Receipt body stacks header, warning box (conditional), hero watt, breakdown lines, totals, and footer pinned to bottom. Spacing uses a 4px base with 8/14/22px steps.

## Elevation & Depth

Flat printed paper, no drop shadows (the tiny-skia software renderer paints blurred shadows as a solid black block). Cards carry 1px hairline borders; top bar is a flat fill.

## Shapes

Square corners everywhere (0px radius). Form language is printed rules: 2px/1px dashed receipt separators, dotted leaders between labels and values, 1px card borders, scalloped 5px notches along the receipt top and bottom edges, 4px solid red base rule under the top bar.

## Components

- **Top bar**: blue band, brand "PC POWER MONITOR / STRUK LISTRIK" (Barlow Bold + SemiBold in paper and pink-tint), three mono tabs (active tab is paper fill with blue text), optional red `UPDATE vX.Y.Z` button, bordered status pill (`LIVE · SENSOR (LHM)` / `ESTIMASI · LHM TIDAK TERDETEKSI` / `MANUAL · N W`).
- **Receipt card**: scalloped paper strip. Header "STRUK PEMAKAIAN LISTRIK" + timestamp, dashed rule, warning box with red `PASANG LHM` / `NYALAKAN LHM` button when CPU watt is estimated, 98px watt numeral with blue "W", red rupiah per hour/day, dotted-leader lines (CPU, GPU, Baseline komponen, Tarif), dashed rule, Hari ini / Bulan ini totals, solid ink rule, Rata-rata / puncak line, footer "TERIMA KASIH · DATA TERSIMPAN LOKAL · MIT".
- **Chart card**: title "DAYA 24 JAM" / "DAYA 7 HARI" in blue, segmented 24 JAM / 7 HARI toggle with blue outline, blue line with 10% blue area, red dashed average line with `RATA-RATA N W` tag on paper, red latest dot, hover crosshair + bordered tooltip, integer Y ticks with `W` on lowest tick, empty-state message.
- **History card**: "RIWAYAT HARIAN" with up to 3 rows (date mono, kWh · avg W, red cost).
- **Summary cards**: eyebrow label + 24px value; Hari Ini blue, Bulan Ini ink, Puncak red.
- **Buttons**: primary (blue fill), ghost (paper, blue border), danger (paper, red border → red fill on hover), update (red fill), tab and segmented variants; all mono uppercase 10px.
- **Inputs**: paper fill, 1px hairline border, blue focus, red border when invalid; pick lists open a paper menu with blue selected row.
- **Settings sections**: paper card with blue Barlow title, dashed rule, two-column field grid; update section shows installed version, CEK UPDATE button, status line, release link.
- **Footer**: 10px mono strip with data path and `MIT · vX.Y.Z`.

## Do's and Don'ts

### Do:
- **Do** keep the receipt card at 392px and the 98px watt numeral as the visual anchor.
- **Do** use PLN blue `#0E3A8C` for structure/chart ink and stamp red `#D62828` for money, warnings, and averages.
- **Do** separate receipt sections with dashed rules and pair labels with values via dotted leaders.
- **Do** use Barlow Condensed for numerals/headings and Share Tech Mono for all receipt/label text.

### Don't:
- **Don't** add rounded corners, gradients, or colored glow shadows.
- **Don't** use neon accents. Dark mode is the same receipt at night — slate paper `#1C2029`, cream ink, sky-blue `#7FB2F0`, coral red `#FF6B5E` — never a generic dark dashboard.
- **Don't** introduce a third font family or a sixth color role.
- **Don't** hide the data source: estimation, live LHM, and manual states always keep their text label.
