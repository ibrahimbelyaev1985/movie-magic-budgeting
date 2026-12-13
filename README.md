<h1 align="center">Movie Magic Budgeting - Film and TV Production Budget Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6f42c1?style=flat" alt="Version 2026"></p>

<p align="center"><i>Movie Magic Budgeting - production budgeting software, above-the-line accounts, fringe rates, multi-currency reporting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Movie Magic Budgeting on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Windows Install Guide</h2>

<p align="center">
  <a href="https://ibrahimbelyaev1985.github.io/movie-magic-budgeting/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Movie Magic Budgeting
​
Movie Magic Budgeting is desktop budgeting software from Cast & Crew for film, television, and streaming productions. It builds above-the-line and below-the-line accounts, applies union and non-union fringe rates, layers global incentives, and produces multi-currency reports for producers and production accountants.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Display | 1366 x 768 | 1920 x 1080, dual monitor |
| Storage | 1 GB free space | 2 GB free space, SSD |
| Data | Local account or shared network drive | Licensed seat with MMB cloud sync |

## Recipes

### Recipe 1: Build a top-sheet from a template

Start a new budget without rebuilding every account from scratch.

1. Choose **File > New** and pick a template such as a studio or union feature budget.
2. In the Globals dialog, set the production name, shoot days, and prep and wrap weeks.
3. Open the Top Sheet view and confirm account totals roll up to the summary lines.
4. Save as a `.mmb` file before editing individual detail accounts.

**Gotcha:** Some templates carry stale fringe rates, so verify union percentages in Globals before circulating the top sheet.

### Recipe 2: Add a below-the-line detail account
​
Insert a new BTL account that feeds the correct top-sheet line.

1. Select the account row above the insertion point in the detail sheet.
2. Choose **Edit > Insert Account** and enter the new account number and description.
3. Assign the account to the correct top-sheet category in the account properties.
4. Enter quantity, unit, and rate, then confirm the total appears on the Top Sheet.

**Gotcha:** An account inserted without a top-sheet link will not appear in summaries or exported reports.

### Recipe 3: Apply fringes to a labor account
​
Attach a fringe group so labor totals include payroll taxes and benefits.

1. Highlight the labor account and open the Fringe dialog.
2. Select the fringe group, for example SAG or IATSE, and apply it to the account.
3. Enter the fringe cap or ceiling if the agreement specifies one.
4. Recalculate the budget and check the fringed total against the agreement schedule.

**Gotcha:** Changing a fringe group's percentage updates every account using it, which can shift other productions if the group is shared.

### Recipe 4: Layer a tax incentive into the budget

Model a rebate or credit without distorting the production's gross cost.

1. Open the Incentives dialog and add a new incentive line for the qualifying jurisdiction.
2. Set the qualifying spend base, percentage, and any cap or labor threshold.
3. Assign the qualifying accounts to the incentive so only eligible spend is counted.
4. Review the Incentives report and confirm the net cost appears alongside the gross.
​
**Gotcha:** Accounts flagged as non-qualifying are excluded silently, so audit the account assignment list before relying on the rebate figure.

### Recipe 5: Produce a multi-currency report

Report budget figures in a second currency for an international financier.

1. Open the Currency settings and add the target currency with its exchange rate.
2. Choose the rate date used by the financier's contract.
3. Run the desired report and select the target currency in the report options.
4. Export to PDF or Excel and confirm both currencies print correctly.

**Gotcha:** Rates are snapshots, so rerunning the report after updating a rate changes every prior total unless you saved the earlier version.

### Recipe 6: Export and compare budget versions

Lay two versions side by side for a negotiation or cost review.

1. Use **File > Save As** to create the v2 copy before making changes.
2. Edit the accounts and fringes in the v2 file.
3. Export both versions to Excel with matching report settings.
4. Use the comparison columns to isolate which accounts and fringed lines moved.

**Gotcha:** Renaming or renumbering accounts between versions breaks the comparison, so keep account numbers stable.

## FAQ

### How do fringe groups interact with union rate tables?

A fringe group stores percentage components and optional caps. Applying a group to a labor account overrides local fringe entry, and editing a union rate table updates accounts only after you reapply or refresh the group.

### Can I work on a budget stored on a shared network drive?

Yes, but only one user should have the `.mmb` file open for editing at a time. Concurrent saves can corrupt the file, so use copies or a versioned workflow on shared drives.

### What does the Top Sheet show that the detail sheet does not?

The Top Sheet rolls qualifying accounts into ATL and BTL summary categories, applies fringes and incentives at the summary level, and exposes the net cost figures. The detail sheet shows only line-level entries.

### How do exchange rate updates affect saved reports?

Rate updates change calculations going forward. Exported PDFs and Excel files retain the totals from the rate in effect at export time, so archive each export if the financier needs a fixed figure.

## Notes

Movie Magic Budgeting is a trademark of Cast & Crew Production Software. Windows is a trademark of Microsoft. Feature names, dialogs, and file behavior described here reflect the desktop release and may differ between versions and license tiers.

<!-- m:11ac073542 -->
