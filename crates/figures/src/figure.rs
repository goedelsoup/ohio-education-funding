//! The scalar registry: [`FIGURES`], the [`Figure`] form it is made of, and the computations no
//! other registry calls.
//!
//! Eleven of the twelve thousand lines here are one array literal. That is what this module is
//! for: while it sat in `lib.rs` the six chart registries and the [`Inputs`] they all read were
//! filed behind it, and the file was seventeen thousand lines long. Nothing moved relative to
//! anything else in the move — the entries are in the order they were written in, because a
//! reorder inside a registry changes the order a sum is accumulated in, that moves the thirteenth
//! digit, and `the_manifest_reproduces_its_pins` would say so.
//!
//! The helpers below are the ones only this registry calls. Whatever a chart also wanted stayed
//! in [`super`], beside [`Inputs`] and the shared statistics.

use edfund_core::stats::{median_interpolated, median_upper_middle};

use super::*;

/// One figure the corpus quotes.
pub struct Figure {
    /// `<crate-directory>/<what-it-is>`. Stable: a corpus node names it, so renaming one is a
    /// corpus edit and the check will say so.
    pub key: &'static str,
    /// The crate that owns the computation, as the corpus cites it — `crates/regime-diff`.
    pub owner: &'static str,
    /// What the number is measured in.
    pub unit: Unit,
    /// What it is, in words, for somebody reading the manifest rather than this file.
    pub label: &'static str,
    /// What this crate means the figure to be. See the module docs for why this is not redundant.
    pub pinned: f64,
    /// How far [`Self::compute`] may sit from [`Self::pinned`]. Zero for a count.
    pub tolerance: f64,
    /// The computation, over inputs built once for the whole manifest.
    pub compute: fn(&Inputs) -> f64,
}

/// How many districts one [`Origin`](project::guarantee_origin::Origin) carries the majority for,
/// over every district the identity reaches.
///
/// A function rather than a field because the two counts and the 314 the identity gives no
/// majority to are one partition of one vector, and three fields computed separately are three
/// things that can stop summing to it.
#[allow(clippy::cast_precision_loss)]
fn carried_by(i: &Inputs, origin: project::guarantee_origin::Origin) -> f64 {
    i.lost_pupils
        .standings
        .iter()
        .filter(|s| s.terms.origin() == Some(origin))
        .count() as f64
}

/// One frozen parameter from `project::indexation`, by the name the table gives it.
fn frozen(name: &str) -> &'static project::indexation::Parameter {
    project::indexation::PARAMETERS
        .iter()
        .find(|parameter| parameter.name == name)
        .expect("the figure names a parameter in the table")
}

/// The mean per-pupil shortfall in one quintile of districts ordered by poverty, 0 lowest.
fn quintile_shortfall(panel: &[DistrictRecord], quintile: usize) -> f64 {
    let rows = project::indexation::incidence(panel);
    let mut paired: Vec<(f64, f64)> = panel
        .iter()
        .zip(&rows)
        .map(|(record, row)| (record.dpia.percentage, row.per_pupil))
        .collect();
    paired.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = paired.len();
    let slice = &paired[quintile * n / 5..(quintile + 1) * n / 5];
    slice.iter().map(|pair| pair.1).sum::<f64>() / slice.len() as f64
}

/// One district's resident pupils per pupil taught, on `dispersion::valuation::TAX_YEAR`.
///
/// # Panics
///
/// If the district does not join both tables, which means one of the fixtures moved.
fn named_ratio(irn: &str) -> f64 {
    dispersion::valuation::district(irn)
        .unwrap_or_else(|| panic!("{irn} joins both tables"))
        .denominator_ratio()
}

/// How many line items one Catalog edition authorises under R.C. 3317.
///
/// # Panics
///
/// If the edition is not in the basis fixture, which means the extract lost a year.
/// Nominal and real growth in the statewide base cost per pupil between two fiscal years.
///
/// Both ends have to carry an amount; every year a figure here names does.
/// One statewide calculator scalar in one fiscal year.
///
/// # Panics
///
/// If the scalar fixture holds no such column for that year, which means the fixture and this
/// manifest have come apart.
fn scalar_at(name: &str, fiscal_year: u16) -> f64 {
    *project::prior_model::scalar(name)
        .get(&fiscal_year)
        .unwrap_or_else(|| panic!("no {name} for FY{fiscal_year}"))
}

fn base_cost_growth(from: u16, to: u16) -> (f64, f64) {
    project::base_cost::growth(from, to).expect("both years carry an amount")
}

/// One fiscal year of the auxiliary services quotient, on every denominator the department
/// published.
///
/// # Panics
///
/// If the greenbooks or the October extract stop reaching the year.
fn auxiliary_rate(fiscal_year: u16) -> project::auxiliary_rate::Rate {
    project::auxiliary_rate::rates()
        .into_iter()
        .find(|rate| rate.fiscal_year == fiscal_year)
        .unwrap_or_else(|| panic!("no auxiliary services quotient for FY{fiscal_year}"))
}

/// The auxiliary services line itself, nominal and real, across two fiscal years.
fn auxiliary_line_growth(from: u16, to: u16) -> (f64, f64) {
    use project::ledger::nonpublic_support as nonpublic;
    let line = nonpublic::series(nonpublic::AUXILIARY_SERVICES, edfund_core::FiscalYear(to));
    let window: Vec<_> = [from, to]
        .iter()
        .filter_map(|year| nonpublic::at(&line, *year))
        .collect();
    nonpublic::growth(&window).expect("the catalog reaches both years")
}

/// The current freeze, as `(the anchor amount restated in FY2026 dollars, what is paid, the loss)`.
///
/// The last of [`project::base_cost::freezes`], which is FY2024's and is still running.
fn base_cost_freeze() -> (f64, f64, f64) {
    let runs = project::base_cost::freezes();
    let current = runs.last().expect("the series holds three freezes");
    project::base_cost::erosion(current).expect("the anchor year deflates")
}

fn chapter_lines(edition: u16) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    {
        project::ledger::line_origins::lines_under("3317")
            .get(&edition)
            .unwrap_or_else(|| panic!("the {edition} edition"))
            .len() as f64
    }
}

/// One district's FY2016 step on [`dispersion::fy2016::BASIS`].
///
/// # Panics
///
/// If the district is not in the step, which means the panel lost a year for it.
fn step_of(inputs: &Inputs, irn: &str) -> f64 {
    inputs
        .basis
        .corrected_step
        .iter()
        .find(|(key, _, _)| key == irn)
        .unwrap_or_else(|| panic!("{irn} is not in the corrected step"))
        .1
}

/// H.B. 643 of the 136th, the corpus's one pending bill.
///
/// Read per figure rather than held on [`Inputs`]: it is one row of a committed TSV, against the
/// FY2027 panel and two draft runs that are not.
///
/// # Panics
///
/// If the draft register does not carry the slug.
fn hb643() -> project::drafts::Draft {
    project::drafts::draft("hb-643-136-introduced").expect("the draft register carries this bill")
}

/// How many of an act's reprinted sections are in one chapter.
fn reprinted_in(act: &str, chapter: &str) -> f64 {
    project::act::headings(act)
        .iter()
        .filter(|heading| heading.starts_with(chapter))
        .count() as f64
}

/// A figure and what it came out at on this run.
pub struct Computed {
    /// The registry entry.
    pub figure: &'static Figure,
    /// What [`Figure::compute`] returned.
    pub value: f64,
}

/// Run every figure in [`FIGURES`], in registry order.
#[must_use]
pub fn compute_all() -> Vec<Computed> {
    let inputs = Inputs::shared();
    FIGURES
        .iter()
        .map(|figure| Computed {
            figure,
            value: (figure.compute)(inputs),
        })
        .collect()
}

/// The two transitions between the three published editions of the EdChoice designated list.
///
/// Shared by the entry and departure figures and by the column that draws the designated set
/// across the three, so the bars and the numbers beside them are one computation.
const EDCHOICE_TRANSITIONS: [(
    dispersion::designated_editions::Edition,
    dispersion::designated_editions::Edition,
); 2] = [
    (
        dispersion::designated_editions::Edition::Y2425,
        dispersion::designated_editions::Edition::Y2526,
    ),
    (
        dispersion::designated_editions::Edition::Y2526,
        dispersion::designated_editions::Edition::Y2627,
    ),
];

/// Buildings that entered the designated set in one transition, optionally only those holding
/// the academic-distress route in the edition they entered.
fn edchoice_entrants(
    before: dispersion::designated_editions::Edition,
    after: dispersion::designated_editions::Edition,
    option_a_only: bool,
) -> usize {
    use dispersion::designated_editions::{changes, keyed, Change};
    let now = keyed(after);
    changes(before, after)
        .into_iter()
        .filter(|(_, change)| *change == Change::Entered)
        .filter(|(key, _)| !option_a_only || now[key].option_a)
        .count()
}

/// Buildings that left the designated set in one transition — undesignated or delisted — holding
/// the academic-distress route in the edition they left.
///
/// Read off the *earlier* edition, because a delisted building has no row in the later one.
fn edchoice_departures_on_option_a(
    before: dispersion::designated_editions::Edition,
    after: dispersion::designated_editions::Edition,
) -> usize {
    use dispersion::designated_editions::{changes, keyed, Change};
    let was = keyed(before);
    changes(before, after)
        .into_iter()
        .filter(|(_, change)| *change != Change::Entered)
        .filter(|(key, _)| was[key].option_a)
        .count()
}

/// How many of the modelled formula's bounds one instrument states.
#[allow(clippy::cast_precision_loss)]
fn family_size(family: project::bounds::Family) -> f64 {
    family.size() as f64
}

/// Which end of the ranked census a figure stands at.
#[derive(Clone, Copy)]
enum Extreme {
    /// The bound the most districts are on.
    Most,
    /// The bound the fewest are on, which is zero and is the finding.
    Least,
}

/// The count at one end of the ranked census.
///
/// # Panics
///
/// If the census is empty, which would mean the modelled formula has no bounds in it.
fn census_extreme(i: &Inputs, end: Extreme) -> usize {
    let ranked = census_ranked(i);
    match end {
        Extreme::Most => ranked.first(),
        Extreme::Least => ranked.last(),
    }
    .expect("the modelled formula has bounds")
    .operative
}

/// One row of the enacted earmark table for ALI 200540.
fn enacted_200540(label: &str) -> f64 {
    budget_analysis::special_education_enhancements(Edition::Enacted, label).second
}

/// The preschool special education program at the department's own stated proration factor.
fn prek_sped_program(i: &Inputs) -> f64 {
    i.panel
        .iter()
        .map(|record| record.preschool_special_education.total)
        .sum()
}

/// A movement in the foundation aid appropriation for one fiscal year, as a magnitude.
///
/// The sign is carried by the figure's key for the reason [`outcome_correlation`] states: prose
/// writes `+$183 million` and `−$101 million`, and the consumer's numeral reader does not read a
/// sign.
///
/// # Panics
///
/// If the year is not in the series, which would mean the appropriation fixtures no longer reach
/// the years the casino channel came online — the two years the whole null result is about.
fn movement(i: &Inputs, fiscal_year: u16) -> f64 {
    i.movements
        .iter()
        .find(|(year, _)| *year == fiscal_year)
        .map(|(_, moved)| moved.abs())
        .unwrap_or_else(|| panic!("FY{fiscal_year} is not in the appropriation series"))
}

/// The movement magnitudes, sorted, which every summary of the noise floor is taken over.
fn movement_magnitudes(i: &Inputs) -> Vec<f64> {
    let mut magnitudes: Vec<f64> = i.movements.iter().map(|(_, moved)| moved.abs()).collect();
    magnitudes.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    magnitudes
}

/// How many House seats each school district has population in.
fn house_reach(i: &Inputs) -> BTreeMap<&str, usize> {
    let mut reach: BTreeMap<&str, usize> = BTreeMap::new();
    for overlap in &i.house {
        *reach.entry(overlap.irn.as_str()).or_default() += 1;
    }
    reach
}

/// How many districts a draft lifts off the guarantee — the count that changes which mechanism
/// pays them rather than how much.
fn lifted_off_the_guarantee(priced: &project::drafts::Priced) -> f64 {
    let effect = priced.effect();
    (effect.baseline.on_guarantee - effect.policy.on_guarantee) as f64
}

/// A correlation over the report card joined to the profile report, as a magnitude.
///
/// The sign is deliberately dropped and carried by the figure's key instead. Prose writes these
/// `−0.846` and `+0.375`, and the consumer's numeral reader does not read a sign — so a figure
/// pinned negative could not be bound to the sentence that states it without the check ignoring
/// direction, which is the one thing #120 was about.
/// The achievement denominator for a year: the mean of the highest two per cent of district
/// scores, with the two per cent taken as a ceiling.
///
/// R.C. 3302.03(D)(1)(c) defines it and does not say how to round "two per cent"; the department
/// publishes the 2024-25 value and only the ceiling reproduces it. See
/// `crates/dispersion/tests/the_weights_behind_the_index.rs`, which is where that is established
/// rather than assumed. This exists because the department publishes the maximum for the current
/// year alone, so any earlier year's has to be recomputed the same way.
/// The TY1981 joint vocational rates implied by the districts sitting just under the floor.
///
/// R.C. 319.301(E)(1) makes the omitted term the excess of a joint vocational district's TY1981
/// current-expense taxes over two-tenths of one per cent of value. Adding a district's shortfall
/// below twenty mills back onto that two-mill base gives the rate the term would have to have
/// been. Returns the smallest and largest across the fourteen.
fn implied_1981_rates(i: &Inputs) -> (f64, f64) {
    let mut implied: Vec<f64> = i
        .profile
        .iter()
        .filter(|d| d.below_twenty_mill_floor() && !d.never_voted_twenty_mills())
        .filter_map(|d| Some(2.0 + (20.0 - d.effective_class1_millage?)))
        .collect();
    implied.sort_by(f64::total_cmp);
    (
        implied.first().copied().unwrap_or(f64::NAN),
        implied.last().copied().unwrap_or(f64::NAN),
    )
}

/// Districts below the three-star release threshold: how many, how many are paid, and how much.
///
/// R.C. 3302.10(N)(1) needs three stars to *begin* a transition out of an academic distress
/// commission, and the performance supplement's progress routes need nothing of the overall
/// rating at all. The gap between the two is what this counts.
fn below_the_release_threshold(i: &Inputs) -> (usize, usize, f64) {
    let below: Vec<_> = i
        .panel
        .iter()
        .filter(|r| r.performance.stars.is_some_and(|s| s < 3.0))
        .collect();
    let paid: Vec<_> = below.iter().filter(|r| r.performance.eligible).collect();
    let total = paid.iter().map(|r| r.performance.amount).sum();
    (below.len(), paid.len(), total)
}

fn achievement_denominator(mut scores: Vec<f64>) -> f64 {
    scores.sort_by(|a, b| b.total_cmp(a));
    let top = (scores.len() * 2).div_ceil(100);
    scores[..top].iter().sum::<f64>() / top as f64
}

/// Every federal identification joined to the building the report card holds for it.
///
/// The join is total — all 408 identifications name a building on the 2024-25 card — which is
/// what lets every count below be a count over one population. Asserted rather than assumed in
/// `crates/dispersion/tests/the_list_the_report_card_does_not_explain.rs`.
fn identified_buildings() -> Vec<(
    dispersion::identified::Identified,
    dispersion::building::Building,
)> {
    let by_irn: BTreeMap<String, dispersion::building::Building> =
        dispersion::building::buildings()
            .into_iter()
            .map(|b| (b.irn.clone(), b))
            .collect();
    dispersion::identified::identifications()
        .into_iter()
        .filter_map(|i| by_irn.get(&i.building_irn).cloned().map(|b| (i, b)))
        .collect()
}

/// The buildings on the Comprehensive Support list, with the identification that put them there.
fn comprehensive_support() -> Vec<(
    dispersion::identified::Identified,
    dispersion::building::Building,
)> {
    identified_buildings()
        .into_iter()
        .filter(|(i, _)| i.status == "csi")
        .collect()
}

/// The Comprehensive Support schools identified more than three years ago.
///
/// The trigger `intervention/more-rigorous-interventions` states — CSI, and no exit within three
/// years — read off the one column that carries it. The 2025 cohorts are excluded whichever route
/// they took, including the 42 whose ATSI clock started in 2022: the plan's three years run from
/// the CSI identification, and theirs is 2025.
fn past_the_three_year_exit() -> Vec<(
    dispersion::identified::Identified,
    dispersion::building::Building,
)> {
    comprehensive_support()
        .into_iter()
        .filter(|(i, _)| matches!(i.year_identified.as_str(), "2018" | "2022"))
        .collect()
}

/// The enacted and actual foundation funding appropriation for one fiscal year.
///
/// Line item 200550, which is the line the FY2020 spending controls landed on and the line the
/// guarantee's statutory base is defined against.
///
/// # Panics
///
/// If the series does not carry both an enacted and an actual figure for that year.
fn foundation_in(fiscal_year: u16) -> (f64, f64) {
    let mut enacted = None;
    let mut actual = None;
    for line in project::ledger::appropriations::lines() {
        if line.line_item != "200550" || line.fiscal_year != fiscal_year {
            continue;
        }
        match line.kind.as_str() {
            "enacted" => enacted = Some(line.amount),
            "actual" => actual = Some(line.amount),
            _ => {}
        }
    }
    match (enacted, actual) {
        (Some(enacted), Some(actual)) => (enacted, actual),
        _ => panic!("FY{fiscal_year} does not carry both an enacted and an actual 200550"),
    }
}

/// The first number LSC writes after `marker` in one of its budget analyses.
///
/// Strips a leading `$` and any thousands separators, and stops at a trailing `%`, `,` or `.`
/// that is not a decimal point. Parsed rather than pinned for the reason [`mills_before`] is: a
/// figure the corpus can only get from prose should fail when the prose moves, not agree with a
/// sentence nobody can find.
///
/// # Panics
///
/// If `marker` is absent, or nothing parseable follows it.
fn amount_after(passage: &str, marker: &str) -> f64 {
    let at = passage
        .find(marker)
        .unwrap_or_else(|| panic!("the analysis no longer says {marker:?}"));
    let rest = &passage[at + marker.len()..];
    let token: String = rest
        .trim_start()
        .trim_start_matches('$')
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .filter(|c| *c != ',')
        .collect();
    token
        .trim_end_matches('.')
        .parse()
        .unwrap_or_else(|_| panic!("what follows {marker:?} is not a number: {token:?}"))
}

/// The millage LSC states immediately before `tail` in one of its budget analyses.
///
/// These figures are read out of committed prose rather than computed over a table, which is the
/// only form the charge-off's last two eras exist in: Ohio Laws' version archive for
/// R.C. 3317.022 begins after the mechanism was retired. Parsing rather than pinning a literal is
/// what makes the figure a check — if LSC's sentence changes shape under a re-extract, this fails
/// instead of quietly agreeing with a number nobody can find any more.
///
/// # Panics
///
/// If `tail` is absent, or the token before the nearest preceding `mill` is not a number. Both
/// mean the extract and this reader have come apart.
fn mills_before(passage: &str, tail: &str) -> f64 {
    let at = passage
        .find(tail)
        .unwrap_or_else(|| panic!("the analysis no longer says {tail:?}"));
    let (head, _) = passage[..at]
        .rsplit_once(" mill")
        .unwrap_or_else(|| panic!("no millage is stated before {tail:?}"));
    head.split_whitespace()
        .next_back()
        .and_then(|token| token.parse().ok())
        .unwrap_or_else(|| panic!("what precedes 'mill' before {tail:?} is not a number"))
}

/// LSC's account of the local share the Evidence-Based Model set, as one paragraph.
fn evidence_based_local_share() -> String {
    project::greenbook::greenbook("hb1").around("Under prior law, school districts contributed", 9)
}

/// The first number written after `marker`, read off the text rather than retyped from it.
///
/// # Panics
///
/// If the marker is absent or no number follows it — which means the extract has changed under
/// the sentence a figure quotes.
fn number_after(text: &str, marker: &str) -> f64 {
    let at = text
        .find(marker)
        .unwrap_or_else(|| panic!("the extract no longer carries {marker:?}"))
        + marker.len();
    let digits: String = text[at..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    digits
        .trim_end_matches('.')
        .parse()
        .unwrap_or_else(|_| panic!("no number follows {marker:?}"))
}

/// The exemption authorities R.C. 3317.021(A)(4)(b) names, in the statute's order.
///
/// The list the Tax Commissioner subtracts from a district's certified exempt value: two chapters
/// and ten sections, among them every tax increment, community reinvestment area and enterprise
/// zone form. Counted off the vendored text so that an amendment adding an authority moves the
/// figure rather than leaving the prose stale.
fn development_exemptions_carved_out() -> Vec<String> {
    const OPEN: &str = "district exempted from taxation under ";
    const CLOSE: &str = " of the Revised Code";
    let body = project::statute::section("3317.021").body;
    let start = body
        .find("(b) The value of real and public utility real property in the district")
        .expect("R.C. 3317.021(A)(4)(b) is no longer worded as it was");
    let clause = &body[start..];
    let from = clause.find(OPEN).expect("(A)(4)(b) names no authority") + OPEN.len();
    let to = from
        + clause[from..]
            .find(CLOSE)
            .expect("(A)(4)(b) does not close");
    clause[from..to]
        .split([',', ' '])
        .filter(|token| token.chars().any(|c| c.is_ascii_digit()))
        .map(|token| token.trim_end_matches('.').to_string())
        .collect()
}

/// LSC's account of what the Bridge formula's state share index implies, as one paragraph.
fn bridge_implied_charge_off() -> String {
    project::greenbook::greenbook("hb59").around("Prior to FY 2010, the school funding formula", 11)
}

/// LSC's account of the targeted assistance payment the Fair School Funding Plan enacted.
///
/// The whole component, both tiers, from the sentence that says what it replaced. Flattened
/// rather than line-anchored because the millage sentences run three of the publisher's lines
/// each with a page footer inside one of them.
fn plan_targeted_assistance() -> String {
    project::greenbook::greenbook("hb110").flat()
}

/// LSC's account of the targeted assistance the plan replaced — Am. Sub. H.B. 59 of the 130th.
fn first_targeted_assistance() -> String {
    project::greenbook::greenbook("hb59").flat()
}

/// LSC's account of capacity aid, the component the plan's capacity tier descends from.
fn capacity_aid(bill: &str) -> String {
    project::greenbook::greenbook(bill).flat()
}

/// The first `n` dollar amounts LSC prints after `marker`, in document order.
///
/// LSC publishes a parameter schedule as a table, and a table survives PDF extraction as a run
/// of `$`-prefixed tokens in reading order with the row labels between them. Reading the run is
/// what makes a figure below a check on the committed extract rather than a literal retyped from
/// it — if the table loses a column under a re-extract, the arithmetic stops agreeing instead of
/// quietly agreeing with a number nobody can find.
///
/// # Panics
///
/// If `marker` is absent, or fewer than `n` amounts follow it. Both mean the extract and this
/// reader have come apart.
fn dollars_after(passage: &str, marker: &str, n: usize) -> Vec<f64> {
    let at = passage
        .find(marker)
        .unwrap_or_else(|| panic!("the analysis no longer says {marker:?}"));
    let out: Vec<f64> = passage[at + marker.len()..]
        .split_whitespace()
        .filter_map(|token| token.strip_prefix('$'))
        .filter_map(|token| token.replace(',', "").parse().ok())
        .take(n)
        .collect();
    assert_eq!(out.len(), n, "only {} amounts follow {marker:?}", out.len());
    out
}

/// A three-column LSC schedule's last column — the third of every group of three.
fn last_column(amounts: &[f64]) -> Vec<f64> {
    amounts.iter().skip(2).step_by(3).copied().collect()
}

/// The six special education weights of the Evidence-Based Model, off H.B. 1's own table.
///
/// The table prints prior law beside current law, so each row carries two numbers and the second
/// is the one the 128th enacted. The Fair School Funding Plan's six are these six times a single
/// constant, which is the figure this feeds.
fn evidence_based_weights() -> [f64; 6] {
    let lsc = project::greenbook::greenbook("hb1").flat();
    let rows = [
        "One \u{2013} Speech only",
        "Two \u{2013} Specific learning disabled, developmentally disabled, other health \u{2013} minor",
        "Three \u{2013} Hearing impaired, severe behavior disabled",
        "Four \u{2013} Vision impaired, other health \u{2013} major",
        "Five \u{2013} Orthopedically disabled, multi-disabled",
        "Six \u{2013} Autism, traumatic brain injury, both visually and hearing impaired",
    ];
    let mut out = [0.0; 6];
    for (slot, row) in out.iter_mut().zip(rows) {
        let at = lsc
            .find(row)
            .unwrap_or_else(|| panic!("H.B. 1's weight table no longer has {row:?}"));
        let pair: Vec<f64> = lsc[at + row.len()..]
            .split_whitespace()
            .filter_map(|token| token.parse().ok())
            .take(2)
            .collect();
        assert_eq!(pair.len(), 2, "{row:?} no longer carries two weights");
        *slot = pair[1];
    }
    out
}

/// The six special education per-pupil amounts of FY2017, the last year they moved.
fn special_education_amounts_fy2017() -> Vec<f64> {
    let lsc = project::greenbook::greenbook("hb64").flat();
    last_column(&dollars_after(
        &lsc,
        "Special Education Per-Pupil Amounts Category FY 2015 FY 2016 FY 2017",
        18,
    ))
}

/// The five career-technical amounts and associated services in FY2017, likewise.
fn career_technical_amounts_fy2017() -> Vec<f64> {
    let lsc = project::greenbook::greenbook("hb64").flat();
    last_column(&dollars_after(
        &lsc,
        "Career-Technical Education and Associated Services Per-Pupil Amounts Category FY 2015 \
         FY 2016 FY 2017",
        18,
    ))
}

/// The single divisor a schedule of dollar amounts implies against a schedule of weights.
///
/// A schedule converted by dividing every amount by one number leaves the six agreeing to the
/// rounding of a four-decimal weight. This returns their mean; the spread is what
/// `crates/project/tests/the_weights_that_were_dollar_amounts.rs` asserts on.
fn implied_divisor(dollars: &[f64], weights: &[f64]) -> f64 {
    assert_eq!(dollars.len(), weights.len());
    dollars.iter().zip(weights).map(|(d, w)| d / w).sum::<f64>() / dollars.len() as f64
}

/// The statewide average base cost per pupil in the plan's first year, as LSC states it.
fn base_cost_fy2022() -> f64 {
    amount_after(
        &project::greenbook::greenbook("hb110").flat(),
        "is used in the calculation of a number of other formula components, is estimated to be ",
    )
}

/// The tangible personal property replacement payments made in one fiscal year.
///
/// # Panics
///
/// If no committed source reports an actual for the year.
fn tpp_paid(fiscal_year: u16) -> f64 {
    project::ledger::appropriations::tpp_replacement_paid(fiscal_year)
        .unwrap_or_else(|| panic!("no replacement payment actual for FY{fiscal_year}"))
}

/// The School District TPP Supplement paid in one fiscal year.
///
/// # Panics
///
/// If no committed source reports an actual for the year.
fn supplement_paid(fiscal_year: u16) -> f64 {
    project::ledger::appropriations::latest_actual("200697", fiscal_year)
        .unwrap_or_else(|| panic!("no TPP supplement actual for FY{fiscal_year}"))
}

/// One appropriation line's enacted amount in one fiscal year.
///
/// # Panics
///
/// If the committed series holds no enacted row for that line and year.
fn enacted_line(line_item: &str, fiscal_year: u16) -> f64 {
    project::ledger::appropriations::lines()
        .into_iter()
        .find(|line| {
            line.line_item == line_item && line.fiscal_year == fiscal_year && line.kind == "enacted"
        })
        .unwrap_or_else(|| panic!("no enacted {line_item} for FY{fiscal_year}"))
        .amount
}

/// The FY2006 base funding supplement table, summed from its four itemised rows.
///
/// Summed rather than read off the table's own total, so that the figure is a check on the four
/// components and not a restatement of a number printed beside them.
fn base_funding_supplements_fy2006() -> f64 {
    let lsc = project::greenbook::greenbook("hb66").flat();
    let rows = [
        "Academic Intervention Services",
        "Professional Development",
        "Data-Based Decision Making",
        "Professional Development \u{2013} Data-Based Decision Making",
    ];
    let at = lsc
        .find("Table 4: Base Funding Supplements Per Pupil, FY 2006 and FY 2007")
        .expect("H.B. 66 no longer carries the base funding supplement table");
    let table = &lsc[at..];
    rows.iter()
        .map(|row| {
            let start = table
                .find(row)
                .unwrap_or_else(|| panic!("the table no longer has {row:?}"));
            dollars_after(&table[start..], row, 1)[0]
        })
        .sum()
}

/// Every building IRN on any of the three federal lists.
fn federally_listed() -> BTreeSet<String> {
    dispersion::identified::identifications()
        .into_iter()
        .map(|i| i.building_irn)
        .collect()
}

/// The 2024-25 Performance Index of a rated building.
///
/// # Panics
///
/// Only when called on a building [`dispersion::building::by_index`] did not drop, which is what
/// every caller here does.
fn building_index(b: &dispersion::building::Building) -> f64 {
    b.performance_index.expect("by_index drops the unrated")
}

/// The most common achievement star rating, and how many districts are rated at all.
fn modal_achievement_rating() -> (usize, usize) {
    let mut counts = [0usize; 6];
    let mut rated = 0;
    for card in dispersion::report_card::report_cards() {
        if let Some(stars) = card.achievement_stars {
            counts[stars as usize] += 1;
            rated += 1;
        }
    }
    (counts.into_iter().max().unwrap_or(0), rated)
}

fn outcome_correlation(
    i: &Inputs,
    x: fn(
        &dispersion::report_card::ReportCard,
        Option<&dispersion::profile::ProfileDistrict>,
    ) -> Option<f64>,
    y: fn(&dispersion::report_card::ReportCard) -> Option<f64>,
) -> f64 {
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for (card, profile) in &i.outcomes {
        if let (Some(a), Some(b)) = (x(card, profile.as_ref()), y(card)) {
            xs.push(a);
            ys.push(b);
        }
    }
    dispersion::wealth_neutrality(&xs, &ys)
        .expect("a paired series")
        .correlation
        .abs()
}

/// The dispersion of operating expenditure per pupil across the profile report.
///
/// Over the 605 districts that report one — the panel is 606 and one district publishes no
/// operating expenditure at all, which is a fact about coverage rather than about spending.
/// One jurisdiction's row of the equity-factor table.
///
/// # Panics
///
/// If the national panel does not carry `state`.
fn equity_of<'a>(i: &'a Inputs, state: &str) -> &'a dispersion::equity_factor::StateEquity {
    i.equity
        .iter()
        .find(|s| s.state == state)
        .expect("the national panel carries this jurisdiction")
}

fn operating_dispersion(i: &Inputs) -> dispersion::Dispersion {
    let column = dispersion::profile::column(&i.profile, |d| d.operating_expenditure_per_pupil);
    dispersion::Dispersion::of(&column).expect("districts report operating expenditure")
}

/// The median of a profile-report column, over the districts reporting it.
fn profile_median(
    i: &Inputs,
    pick: fn(&dispersion::profile::ProfileDistrict) -> Option<f64>,
) -> f64 {
    let column = dispersion::profile::column(&i.profile, pick);
    dispersion::Dispersion::of(&column)
        .expect("the profile report is not empty")
        .median
}

/// Every district's millage reduction as a fraction of what its voters approved, ascending.
///
/// The per-district ratio, and the median of *that* — not one minus the ratio of the two medians,
/// which is a different and meaningless quantity.
fn millage_reductions(i: &Inputs) -> Vec<f64> {
    let mut out: Vec<f64> = i
        .profile
        .iter()
        .filter_map(|d| Some(1.0 - d.effective_class1_millage? / d.current_operating_millage?))
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

/// Districts at exactly twenty mills on a chosen rate, in one tax year of Table SD-1.
fn sd1_at_twenty(
    i: &Inputs,
    tax_year: u16,
    pick: fn(&dispersion::sd1::TaxRow) -> Option<f64>,
) -> usize {
    i.sd1
        .iter()
        .filter(|row| row.tax_year == tax_year)
        .filter(|row| pick(row).is_some_and(|rate| (rate - 20.0).abs() < 0.005))
        .count()
}

/// Districts whose Table SD-1 utility millage matches the FY2024 profile's voted current
/// operating millage to the abstract's two-decimal grain, TY2023.
fn utility_millage_matches_voted() -> usize {
    dispersion::profile::districts()
        .into_iter()
        .filter(|district| {
            let Some(voted) = district.current_operating_millage else {
                return false;
            };
            dispersion::sd1::at(&district.irn, 2023)
                .as_ref()
                .and_then(dispersion::sd1::gross_millage)
                .is_some_and(|gross| (gross - voted).abs() <= 0.005 + 1e-9)
        })
        .count()
}

/// One district's year-over-year growth in a class quantity, Table SD-1.
fn sd1_class_growth(
    irn: &str,
    to_year: u16,
    class: dispersion::sd1::Class,
    pick: fn(dispersion::sd1::Class, &dispersion::sd1::TaxRow) -> Option<f64>,
) -> f64 {
    let (Some(before), Some(after)) = (
        dispersion::sd1::at(irn, to_year - 1),
        dispersion::sd1::at(irn, to_year),
    ) else {
        return f64::NAN;
    };
    match (pick(class, &before), pick(class, &after)) {
        (Some(from), Some(to)) if from > 0.0 => to / from - 1.0,
        _ => f64::NAN,
    }
}

/// One district's published class rate for one tax year, Table SD-1.
fn sd1_class_rate(irn: &str, tax_year: u16, class: dispersion::sd1::Class) -> f64 {
    dispersion::sd1::at(irn, tax_year)
        .and_then(|row| class.rate(&row))
        .unwrap_or(f64::NAN)
}

/// The Class I rate implied by the charges, in mills.
///
/// TY2023's workbook publishes the rate to two decimals and the shortfalls below are read in the
/// fifth, so this recomputes rather than reading the column.
fn sd1_class1_rate(row: &dispersion::sd1::TaxRow) -> Option<f64> {
    let value = row.class1_value?;
    let taxes = row.class1_taxes_charged?;
    (value > 0.0).then(|| taxes / value * 1000.0)
}

/// How many districts carry a joint vocational operating levy in one tax year, and how many
/// carry none.
///
/// The difference between Table SD-1's two taxes-charged columns is the joint vocational levy on
/// a district's own parcels, so it is also the membership list the abstract never states.
/// Total state support to the joint vocational districts in one fiscal year.
///
/// Summed from the per-district rows rather than carried as a scalar, so a year that lost a
/// district would move the figure instead of leaving a stale total in place.
fn jvsd_total_state_support(i: &Inputs, fiscal_year: u16) -> f64 {
    i.jvsd
        .iter()
        .filter(|district| district.fiscal_year == fiscal_year)
        .map(|district| district.total_state_support)
        .sum()
}

fn joint_vocational_membership(i: &Inputs, tax_year: u16) -> (usize, usize) {
    let rows: Vec<&dispersion::sd1::TaxRow> = i
        .sd1
        .iter()
        .filter(|row| row.tax_year == tax_year)
        .collect();
    let members = rows
        .iter()
        .filter(|row| dispersion::sd1::joint_vocational_tax(row).is_some_and(|tax| tax > 0.5))
        .count();
    (members, rows.len() - members)
}

/// The two class rates one county's districts fit, taken as one joint vocational district's.
fn county_joint_vocational_fit(
    i: &Inputs,
    county: &str,
    tax_year: u16,
) -> Option<dispersion::sd1::JointVocationalFit> {
    let group: Vec<&dispersion::sd1::TaxRow> = i
        .sd1
        .iter()
        .filter(|row| row.tax_year == tax_year && row.county.eq_ignore_ascii_case(county))
        .collect();
    dispersion::sd1::joint_vocational_fit(&group)
}

/// How far one district sits below the twenty-mill floor, in mills.
fn floor_shortfall(i: &Inputs, irn: &str, tax_year: u16) -> f64 {
    i.sd1
        .iter()
        .find(|row| row.irn == irn && row.tax_year == tax_year)
        .and_then(sd1_class1_rate)
        .map_or(f64::NAN, |rate| 20.0 - rate)
}

/// Districts below the floor on the computed rate in every tax year the abstract carries.
///
/// The persistence is the point: R.C. 319.301(D)(1) recomputes the reduction percentage annually,
/// so a rounding residual would not reproduce.
fn below_the_floor_in_every_tax_year(i: &Inputs) -> usize {
    let years = dispersion::sd1::tax_years();
    let mut by_district: BTreeMap<&str, usize> = BTreeMap::new();
    for row in &i.sd1 {
        if sd1_class1_rate(row).is_some_and(|rate| rate < 20.0 - 5e-5) {
            *by_district.entry(row.irn.as_str()).or_default() += 1;
        }
    }
    by_district
        .values()
        .filter(|seen| **seen == years.len())
        .count()
}

/// One year of the relief control series.
fn relief_aggregate(fiscal_year: u16, pick: fn(&project::esser::YearOfBoth) -> Option<f64>) -> f64 {
    project::esser::federal_against_the_general_fund()
        .get(&fiscal_year)
        .and_then(pick)
        .unwrap_or(f64::NAN)
}

/// Eastland-Fairfield's row in the F-33 Ohio panel for one fiscal year.
fn eastland_fairfield(fiscal_year: u16) -> Option<dispersion::ohio_panel::PanelRow> {
    dispersion::ohio_panel::panel()
        .into_iter()
        .find(|row| row.irn == "051003" && row.fiscal_year == fiscal_year)
}

/// One field of its last closed year in the Auditor's district finances.
fn eastland_fairfield_finances(
    pick: fn(&project::finances::YearRecord) -> Option<edfund_core::Dollars>,
) -> f64 {
    let panel = project::finances::finances();
    project::finances::for_district(&panel, "051003")
        .and_then(|d| d.years.last())
        .and_then(pick)
        .unwrap_or(f64::NAN)
}

/// Districts on Eastland's planning-district roster whose Table SD-1 row carries a joint
/// vocational levy in the later quiet tax year — its members by statute rather than by contract.
fn eastland_fairfield_levying_members() -> usize {
    let roster: BTreeSet<String> = dispersion::ctpd_membership::roster("200036")
        .into_iter()
        .filter_map(|member| member.district_irn)
        .collect();
    let tax_year = project::joint_vocational::QUIET_TAX_YEARS[1];
    dispersion::sd1::rows()
        .iter()
        .filter(|row| row.tax_year == tax_year && roster.contains(&row.irn))
        .filter(|row| project::joint_vocational::levy(row) > 0.0)
        .count()
}

/// Rows in the F-33 Ohio panel belonging to a joint vocational district.
fn joint_vocational_panel_rows() -> usize {
    let joint: BTreeSet<String> = dispersion::lea_directory::joint_vocational_districts()
        .into_keys()
        .collect();
    dispersion::ohio_panel::panel()
        .into_iter()
        .filter(|row| joint.contains(&row.irn))
        .count()
}

/// The median comparable district's current spending per pupil in one fiscal year.
fn comparable_median_spending_per_pupil(fiscal_year: u16) -> f64 {
    let mut per_pupil: Vec<f64> = dispersion::ohio_panel::panel()
        .into_iter()
        .filter(|row| row.comparable && row.fiscal_year == fiscal_year && row.enrollment > 0.0)
        .filter_map(|row| Some(row.current_spending? / row.enrollment))
        .collect();
    per_pupil.sort_by(f64::total_cmp);
    per_pupil
        .get(per_pupil.len() / 2)
        .copied()
        .unwrap_or(f64::NAN)
}

/// Guarantee status, Performance Index and poverty over the districts carrying all three.
fn guarantee_against_achievement(i: &Inputs) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let (mut guarantee, mut index, mut poverty) = (Vec::new(), Vec::new(), Vec::new());
    for record in &i.joined {
        if let (Some(pi), Some(ed)) = (
            record.outcome.performance_index,
            record.economically_disadvantaged,
        ) {
            guarantee.push(if record.on_guarantee() { 1.0 } else { 0.0 });
            index.push(pi);
            poverty.push(ed);
        }
    }
    (guarantee, index, poverty)
}

/// The median Performance Index of the districts on, or off, the guarantee.
fn median_index(i: &Inputs, on_guarantee: bool) -> f64 {
    median_interpolated(
        i.joined
            .iter()
            .filter(|r| r.on_guarantee() == on_guarantee)
            .filter_map(|r| r.outcome.performance_index),
    )
    .expect("districts on both sides of the guarantee")
}

/// Districts big enough for an identification *rate* to mean anything.
///
/// The same hundred-pupil floor `project`'s own test applies: below it, one identified pupil
/// Districts the guarantee actually pays, which is the population three nodes state a count for.
fn on_the_guarantee(i: &Inputs) -> Vec<&DistrictRecord> {
    i.panel.iter().filter(|r| r.on_guarantee()).collect()
}

/// Statewide special education ADM and aid, by category. Index 0 is Category 1.
fn special_education_totals(i: &Inputs) -> ([f64; 6], [f64; 6]) {
    let mut adm = [0.0; 6];
    let mut aid = [0.0; 6];
    for record in &i.panel {
        for k in 0..6 {
            adm[k] += record.special_education.adm[k];
            aid[k] += record.special_education.aid[k];
        }
    }
    (adm, aid)
}

/// One category's share of the programme, by pupils and by money.
fn special_education_shares(i: &Inputs, category: usize) -> (f64, f64) {
    let (adm, aid) = special_education_totals(i);
    let k = category - 1;
    (
        adm[k] / adm.iter().sum::<f64>(),
        aid[k] / aid.iter().sum::<f64>(),
    )
}

/// moves a district's share by a percentage point and the rate stops describing practice.
fn sizeable(i: &Inputs) -> Vec<&DistrictRecord> {
    i.panel
        .iter()
        .filter(|r| r.current_year_adm >= 100.0)
        .collect()
}

/// The share of a district's roll it identifies as gifted.
fn identified_share(r: &DistrictRecord) -> f64 {
    (r.gifted.fte_k8 + r.gifted.fte_9_12) / r.current_year_adm
}

/// The performance supplement per pupil by economically-disadvantaged quintile, least-poor first,
/// with the share of each band that qualifies.
///
/// Quintiled on `dpia.percentage` and paid per `categorical_enrolled_adm`, which is the pairing
/// the supplement is actually computed over.
fn performance_quintiles(i: &Inputs) -> [(f64, f64); 5] {
    let mut sample: Vec<(f64, f64, bool)> = i
        .panel
        .iter()
        .filter_map(|r| {
            let adm = r.categorical_enrolled_adm;
            (adm > 0.0 && r.dpia.percentage > 0.0).then(|| {
                (
                    r.dpia.percentage,
                    r.performance.amount / adm,
                    r.performance.eligible,
                )
            })
        })
        .collect();
    sample.sort_by(|a, b| a.0.total_cmp(&b.0));
    let size = sample.len() / 5;
    let mut out = [(0.0, 0.0); 5];
    for (k, slot) in out.iter_mut().enumerate() {
        let band = if k == 4 {
            &sample[4 * size..]
        } else {
            &sample[k * size..(k + 1) * size]
        };
        let per_pupil = band.iter().map(|b| b.1).sum::<f64>() / band.len() as f64;
        let qualifying = band.iter().filter(|b| b.2).count() as f64 / band.len() as f64;
        *slot = (per_pupil, qualifying);
    }
    out
}

/// Districts that missed the three-per-cent enrolment-growth cliff by less than three tenths of a
/// point, with what clearing it would have paid each.
fn just_below_the_growth_cliff(i: &Inputs) -> Vec<(&str, f64, f64)> {
    let mut out: Vec<(&str, f64, f64)> = i
        .panel
        .iter()
        .filter(|r| !r.supplements.growth_eligible && r.supplements.enrollment_change > 0.027)
        .map(|r| {
            (
                r.name.as_str(),
                r.supplements.enrollment_change,
                r.current_year_adm
                    * project::panel::supplements::ENROLLMENT_GROWTH_SUPPLEMENT_PER_PUPIL,
            )
        })
        .collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}

/// Ohio's row of the Census state table.
fn ohio(i: &Inputs) -> &dispersion::census_states::StateFinance {
    i.states
        .iter()
        .find(|s| s.name == "Ohio")
        .expect("the state table holds Ohio")
}

/// A national figure per pupil, in dollars, from the survey's thousands.
fn national_per_pupil(
    i: &Inputs,
    pick: fn(&dispersion::census_states::StateFinance) -> f64,
) -> f64 {
    i.states.iter().map(pick).sum::<f64>() * 1_000.0
        / i.states.iter().map(|s| s.enrollment).sum::<f64>()
}

/// A national share of total revenue: the aggregate, not the mean of fifty-one state shares.
fn national_share(i: &Inputs, pick: fn(&dispersion::census_states::StateFinance) -> f64) -> f64 {
    let total: f64 = i.states.iter().map(|s| s.total_revenue).sum();
    i.states.iter().map(pick).sum::<f64>() / total
}

/// Districts whose regime difference has a total, i.e. where both regimes can be valued.
fn with_a_total(diffs: &[RegimeDiff]) -> usize {
    diffs
        .iter()
        .filter(|d| d.total_difference().is_some())
        .count()
}

/// Districts the charge-off would have left with no base cost aid at all.
fn zeroed(diffs: &[RegimeDiff]) -> usize {
    diffs
        .iter()
        .filter(|d| d.predecessor_total == Some(0.0))
        .count()
}

/// The median total difference per pupil, over the districts that have one.
///
/// The upper middle, which is what the bound cell was computed on.
fn median_difference(diffs: &[RegimeDiff]) -> f64 {
    median_upper_middle(diffs.iter().filter_map(RegimeDiff::total_difference))
        .expect("districts carry a regime difference")
}

/// One cell of Table 5 of the FY2026-27 redbook: LSC's estimate of a scholarship programme's
/// payments in a fiscal year, or the channel's where `program` is `channel`.
///
/// An **estimate** and not an appropriation. The executive proposal allocates no amount to any
/// individual scholarship programme, so this table is the only committed statement of the channel
/// by programme and fiscal period, and it is LSC's arithmetic rather than the bill's.
///
/// # Panics
///
/// If the census holds no Table 5 row for that programme and year.
fn table_five(program: &str, year: u16) -> f64 {
    use project::scholarship::bounds;
    bounds::of(program, bounds::Measure::Payments)
        .into_iter()
        .find(|b| b.source == "dew-redbook-table-5" && b.year.0 == year)
        .unwrap_or_else(|| panic!("Table 5 has no {program} row for FY{year}"))
        .value
}

/// One cell of Table 3 of the FY2026-27 greenbook: the same estimate, made again for the act as
/// enacted, and carrying a student column the redbook's Table 5 never had.
///
/// Still an estimate. The enacted analysis repeats the proposal's sentence that the budget "does
/// not allocate specific amounts to each scholarship program", so the enactment does not turn the
/// table into a schedule; what it does is say what moved. Three of the five programmes do not.
///
/// # Panics
///
/// If the census holds no Table 3 row for that programme, measure and year.
fn table_three(program: &str, measure: project::scholarship::bounds::Measure, year: u16) -> f64 {
    use project::scholarship::bounds;
    bounds::of(program, measure)
        .into_iter()
        .find(|b| b.source == "dew-greenbook-table-3" && b.year.0 == year)
        .unwrap_or_else(|| panic!("Table 3 has no {program} row for FY{year}"))
        .value
}

/// A Traditional EdChoice FY2026 figure from LSC's January 2026 *Budget Footnotes*.
///
/// # Panics
///
/// If the census holds no Footnotes row for that measure.
fn footnotes_traditional_fy2026(measure: project::scholarship::bounds::Measure) -> f64 {
    use project::scholarship::bounds;
    bounds::of("traditional-edchoice", measure)
        .into_iter()
        .find(|b| b.source == "budget-footnotes-2026-01" && b.year.0 == 2026)
        .unwrap_or_else(|| panic!("the Footnotes have no traditional {measure:?} row"))
        .value
}

/// Every figure this repository exports for the corpus to be checked against.
///
/// Ordered by owning crate, then by what the figure is about. The order is the manifest's order,
/// so keep it stable: reordering rewrites a committed artefact for no reason.
pub static FIGURES: &[Figure] = &[
    // ---- crates/bundle -----------------------------------------------------------------------
    //
    // The report card's statewide outcome block, which two `metric/` nodes quote between them:
    // the federal-share distribution on `per-pupil-operating-expenditure`, and the two value-added
    // agreement statistics on `progress-value-added`.
    //
    // Reached through `build::outcome_statewide` rather than `build()`, which would rebuild every
    // panel in the bundle to read one struct.
    Figure {
        key: "bundle/median-federal-share-of-operating-spending",
        owner: "crates/bundle",
        unit: Unit::Share,
        label: "The median district's federal share of operating spending, 2024-25",
        pinned: 0.042_038_401_6,
        tolerance: 0.000_01,
        compute: |i| i.outcome_block.median_federal_share,
    },
    Figure {
        key: "bundle/max-federal-share-of-operating-spending",
        owner: "crates/bundle",
        unit: Unit::Share,
        label: "The highest federal share in the state \u{2014} the most exposed district in \
                Ohio to a decision Ohio does not make",
        pinned: 0.290_419_691_9,
        tolerance: 0.000_01,
        compute: |i| i.outcome_block.max_federal_share,
    },
    Figure {
        key: "bundle/districts-over-a-tenth-federal",
        owner: "crates/bundle",
        unit: Unit::Count,
        label: "Districts where more than a tenth of operating spending is federal",
        pinned: 49.0,
        tolerance: 0.0,
        compute: |i| i.outcome_block.federal_share_above_tenth as f64,
    },
    // Both halves of the correlation, because the raw one must never be quoted alone: federal
    // money is allocated substantially by poverty, so raw is very largely the poverty
    // relationship read backwards. A magnitude each, since prose writes the minus sign and the
    // numeral reader cannot see it.
    Figure {
        key: "bundle/federal-share-against-performance-raw",
        owner: "crates/bundle",
        unit: Unit::Ratio,
        label: "Federal share against the Performance Index, raw",
        pinned: 0.546_227_415_1,
        tolerance: 0.000_01,
        compute: |i| i.outcome_block.federal_share_vs_performance_raw.abs(),
    },
    Figure {
        key: "bundle/federal-share-against-performance-controlled",
        owner: "crates/bundle",
        unit: Unit::Ratio,
        label: "The same, holding economic disadvantage constant \u{2014} the figure that says \
                anything, and a fifth the size of the one that does not",
        pinned: 0.114_562_368_9,
        tolerance: 0.000_01,
        compute: |i| i.outcome_block.federal_share_vs_performance.abs(),
    },
    // The two growth measures, for `progress-value-added`.
    Figure {
        key: "bundle/growth-measures-determinate",
        owner: "crates/bundle",
        unit: Unit::Count,
        label: "Districts printing a non-zero value on both the one-year and three-year growth \
                measures \u{2014} the denominator the disagreement is counted over",
        pinned: 534.0,
        tolerance: 0.0,
        compute: |i| i.outcome_block.growth_measures_determinate as f64,
    },
    Figure {
        key: "bundle/growth-measures-disagree",
        owner: "crates/bundle",
        unit: Unit::Count,
        label: "Of those, how many point opposite ways",
        pinned: 44.0,
        tolerance: 0.0,
        compute: |i| i.outcome_block.growth_measures_disagree as f64,
    },
    Figure {
        key: "bundle/growth-measures-disagree-materially",
        owner: "crates/bundle",
        unit: Unit::Count,
        label: "How many disagree with both magnitudes past 0.05 \u{2014} it is zero, which is \
                what makes the disagreement readable as noise around a district sitting on zero",
        pinned: 0.0,
        tolerance: 0.0,
        compute: |i| i.outcome_block.growth_measures_disagree_materially as f64,
    },
    Figure {
        key: "bundle/growth-measure-agreement",
        owner: "crates/bundle",
        unit: Unit::Ratio,
        label: "The correlation between the one-year and three-year growth measures across the \
                districts determinate on both",
        pinned: 0.903_134_341_1,
        tolerance: 0.000_01,
        compute: |i| i.outcome_block.growth_measure_agreement,
    },
    // ---- crates/deflator ---------------------------------------------------------------------
    //
    // The one figure family here that is a time series rather than a distribution over districts.
    // `metric/per-pupil-operating-expenditure` states the whole restated series and then five
    // sentences about its shape; the sentences are what is exported, because the series itself is
    // in the node as a table and a reader acts on the claims made about it.
    //
    // Every one of these is a `[verified]` claim that stood on nothing a corpus check could reach.
    Figure {
        key: "deflator/real-operating-expenditure-growth",
        owner: "crates/deflator",
        unit: Unit::Share,
        label: "Real growth in Ohio operating expenditure per pupil, FY2000 to FY2022, \
                including federal relief",
        pinned: 0.261_147_73,
        tolerance: 0.000_01,
        compute: |_| deflator::ohio_epp::real_growth_from_fy2000(),
    },
    Figure {
        key: "deflator/real-operating-expenditure-growth-excluding-relief",
        owner: "crates/deflator",
        unit: Unit::Share,
        label: "The same growth on the FY2022 figure that excludes federal COVID relief funds",
        pinned: 0.193_536_25,
        tolerance: 0.000_01,
        compute: |_| deflator::ohio_epp::real_growth_from_fy2000_ex_relief(),
    },
    Figure {
        key: "deflator/nominal-operating-expenditure-growth",
        owner: "crates/deflator",
        unit: Unit::Share,
        label: "The same span undeflated \u{2014} the figure the same record supports and which \
                reads four times larger",
        pinned: 1.167_586_69,
        tolerance: 0.000_01,
        compute: |_| {
            let series = deflator::ohio_epp::nominal_series();
            series[series.len() - 1].dollars / series[0].dollars - 1.0
        },
    },
    Figure {
        key: "deflator/real-operating-expenditure-fy2000",
        owner: "crates/deflator",
        unit: Unit::Dollars,
        label: "Ohio operating expenditure per pupil, FY2000, in constant FY2022 dollars",
        pinned: 12_142.907_28,
        tolerance: 0.01,
        compute: |_| deflator::ohio_epp::real_at(edfund_core::FiscalYear(2000)),
    },
    Figure {
        key: "deflator/real-operating-expenditure-peak",
        owner: "crates/deflator",
        unit: Unit::Dollars,
        label: "The real peak of the series \u{2014} FY2020, two years before the nominal peak",
        pinned: 15_746.733_67,
        tolerance: 0.01,
        compute: |_| deflator::ohio_epp::real_at(edfund_core::FiscalYear(2020)),
    },
    // A magnitude with the direction in the key, per the convention the second tranche set: a
    // signed pin cannot be matched, because the numeral reader sees `7%` and never the minus.
    Figure {
        key: "deflator/real-operating-expenditure-trough-decline",
        owner: "crates/deflator",
        unit: Unit::Share,
        label: "How far the real series fell from FY2010 to FY2014 \u{2014} the decline the \
                nominal series conceals entirely",
        pinned: 0.069_168_25,
        tolerance: 0.000_01,
        compute: |_| {
            1.0 - deflator::ohio_epp::real_at(edfund_core::FiscalYear(2014))
                / deflator::ohio_epp::real_at(edfund_core::FiscalYear(2010))
        },
    },
    Figure {
        key: "deflator/operating-expenditure-fy2022-excluding-relief",
        owner: "crates/deflator",
        unit: Unit::Dollars,
        label: "FY2022 operating expenditure per pupil excluding federal COVID relief funds",
        pinned: 14_493.0,
        tolerance: 0.0,
        compute: |_| deflator::ohio_epp::FY2022_EX_RELIEF,
    },
    Figure {
        key: "deflator/relief-funds-per-pupil-fy2022",
        owner: "crates/deflator",
        unit: Unit::Dollars,
        label: "The gap between the two FY2022 figures \u{2014} federal relief, per pupil",
        pinned: 821.0,
        tolerance: 0.0,
        compute: |_| {
            let series = deflator::ohio_epp::nominal_series();
            series[series.len() - 1].dollars - deflator::ohio_epp::FY2022_EX_RELIEF
        },
    },
    Figure {
        key: "deflator/cpi-growth-fy2000-fy2022",
        owner: "crates/deflator",
        unit: Unit::Share,
        label: "CPI-U growth over the same span, which is what separates the two readings",
        pinned: 0.718_741_08,
        tolerance: 0.000_01,
        compute: |_| {
            deflator::CpiSeries::cpi_u_june()
                .index_growth(edfund_core::FiscalYear(2000), edfund_core::FiscalYear(2022))
                .expect("both endpoints are in the CPI series")
        },
    },
    // ---- crates/dispersion -------------------------------------------------------------------
    //
    // `ohio_by_local_wealth` quartiles the comparable Ohio districts of the Census F-33 panel by
    // local revenue per pupil and reads the other two levels of government against it. The equity
    // node prints the whole 4x3 table and then three sentences about it; the sentences are what
    // is exported here, because a reader acts on those and the table is the working.
    Figure {
        key: "dispersion/comparable-ohio-districts-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Ohio districts the Census F-33 comparability filter admits, FY2022",
        pinned: 611.0,
        tolerance: 0.0,
        compute: |i| i.quartiles.iter().map(|q| q.districts).sum::<usize>() as f64,
    },
    Figure {
        key: "dispersion/poorest-quartile-local-revenue-per-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Local revenue per pupil in the poorest quartile of Ohio districts, FY2022",
        pinned: 4_342.0,
        tolerance: 1.0,
        compute: |i| i.quartiles[0].local_per_pupil,
    },
    Figure {
        key: "dispersion/richest-quartile-local-revenue-per-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Local revenue per pupil in the richest quartile of Ohio districts, FY2022",
        pinned: 13_932.0,
        tolerance: 1.0,
        compute: |i| i.quartiles[3].local_per_pupil,
    },
    Figure {
        key: "project/bienniums-coupling-no-dollar-to-a-rating",
        owner: "crates/project",
        unit: Unit::Count,
        label: "LSC greenbooks from FY2002 to FY2024 carrying no rating-driven formula payment \
                at all, of twelve",
        pinned: 7.0,
        tolerance: 0.0,
        compute: |_| project::rating_payments::quiet().len() as f64,
    },
    Figure {
        key: "project/rating-driven-formula-couplings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Points at which an Ohio accountability rating has determined a formula payment, \
                FY2002 to FY2027",
        pinned: 6.0,
        tolerance: 0.0,
        compute: |_| project::rating_payments::formula_couplings().len() as f64,
    },
    Figure {
        key: "project/closing-the-achievement-gap-rate",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The share of the formula amount Closing the Achievement Gap paid per pupil in \
                FY2008, in percentage points — Ohio's first rating-driven formula payment",
        pinned: 0.15,
        tolerance: 0.0001,
        compute: |_| {
            // Tied to the greenbook rather than restated: LSC writes the rate twice, as a
            // multiplier and as a percentage, and this is the second.
            project::rating_payments::stated("hb119", "on a per student basis, 0.15% of the", 0.15)
        },
    },
    Figure {
        key: "project/closing-the-achievement-gap-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts qualifying for it — those with both an academic distress index and a \
                poverty index of 1.0 or above",
        pinned: 31.0,
        tolerance: 0.0,
        compute: |_| {
            project::rating_payments::stated(
                "hb119",
                "Thirty-one districts have both academic distress indices and poverty indices greater than or equal to one",
                31.0,
            )
        },
    },
    Figure {
        key: "project/general-fund-transfers-fy2020",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Transfers, advances and note proceeds into Ohio districts' general funds, FY2020 \
                — the year before the relief window",
        pinned: 281_900_000.0,
        tolerance: 500_000.0,
        compute: |i| i.transfers[&2020].transfers(),
    },
    Figure {
        key: "project/general-fund-transfers-fy2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same line at its peak, FY2024",
        pinned: 720_500_000.0,
        tolerance: 500_000.0,
        compute: |i| i.transfers[&2024].transfers(),
    },
    Figure {
        key: "project/general-fund-transfers-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And in FY2025, the first year after the grants ended",
        pinned: 433_500_000.0,
        tolerance: 500_000.0,
        compute: |i| i.transfers[&2025].transfers(),
    },
    Figure {
        key: "project/general-fund-ending-cash-fy2020",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "General fund ending cash summed over every body reporting it, FY2020",
        pinned: 8_367_400_000.0,
        tolerance: 500_000.0,
        compute: |_| project::finances::statewide(edfund_core::FiscalYear(2020), |year| year.ending_cash).1,
    },
    Figure {
        key: "project/general-fund-ending-cash-fy2021",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "General fund ending cash summed over every body reporting it, FY2021",
        pinned: 9_234_400_000.0,
        tolerance: 500_000.0,
        compute: |_| project::finances::statewide(edfund_core::FiscalYear(2021), |year| year.ending_cash).1,
    },
    Figure {
        key: "project/general-fund-ending-cash-fy2022",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "General fund ending cash summed over every body reporting it, FY2022",
        pinned: 9_861_000_000.0,
        tolerance: 500_000.0,
        compute: |_| project::finances::statewide(edfund_core::FiscalYear(2022), |year| year.ending_cash).1,
    },
    Figure {
        key: "project/general-fund-ending-cash-fy2023",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "General fund ending cash summed over every body reporting it, FY2023",
        pinned: 10_262_300_000.0,
        tolerance: 500_000.0,
        compute: |_| project::finances::statewide(edfund_core::FiscalYear(2023), |year| year.ending_cash).1,
    },
    Figure {
        key: "project/general-fund-ending-cash-fy2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "General fund ending cash summed over every body reporting it, FY2024",
        pinned: 11_204_700_000.0,
        tolerance: 500_000.0,
        compute: |_| project::finances::statewide(edfund_core::FiscalYear(2024), |year| year.ending_cash).1,
    },
    Figure {
        key: "project/general-fund-ending-cash-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "General fund ending cash summed over every body reporting it, FY2025",
        pinned: 9_135_500_000.0,
        tolerance: 500_000.0,
        compute: |_| project::finances::statewide(edfund_core::FiscalYear(2025), |year| year.ending_cash).1,
    },
    Figure {
        key: "project/statewide-enrolled-adm-fy2023",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Statewide enrolled ADM, FY2023, over the 611 districts the department \
                publishes it for",
        pinned: 1_462_689.76,
        tolerance: 0.01,
        compute: |_| project::counts::adm_statewide().get(&2023).map_or(0.0, |&(_, total)| total),
    },
    Figure {
        key: "project/statewide-enrolled-adm-fy2024",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Statewide enrolled ADM, FY2024, over the 611 districts the department \
                publishes it for",
        pinned: 1_439_668.16,
        tolerance: 0.01,
        compute: |_| project::counts::adm_statewide().get(&2024).map_or(0.0, |&(_, total)| total),
    },
    Figure {
        key: "project/statewide-enrolled-adm-fy2025",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Statewide enrolled ADM, FY2025, over the 611 districts the department \
                publishes it for",
        pinned: 1_423_262.96,
        tolerance: 0.01,
        compute: |_| project::counts::adm_statewide().get(&2025).map_or(0.0, |&(_, total)| total),
    },
    Figure {
        key: "project/statewide-enrolled-adm-fy2026",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Statewide enrolled ADM, FY2026, over the 611 districts the department \
                publishes it for",
        pinned: 1_401_939.39,
        tolerance: 0.01,
        compute: |_| project::counts::adm_statewide().get(&2026).map_or(0.0, |&(_, total)| total),
    },
    Figure {
        key: "project/cash-build-up-against-relief",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How closely a district's FY2021-FY2024 cash build-up tracks the federal relief it \
                received — the correlation, across 606 districts",
        pinned: 0.0751,
        tolerance: 0.0005,
        compute: |_| project::transfers::build_up_against_relief(),
    },
    Figure {
        key: "project/excess-transfers-share-of-the-build-up",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Transfers into the general fund across FY2021-FY2024 above both baseline years' \
                level, as a share of the cash build-up — the ceiling on what relief can explain",
        pinned: 0.3131,
        tolerance: 0.0005,
        compute: |i| i.attribution_both.excess_share(),
    },
    Figure {
        key: "project/relief-attributable-share-of-the-build-up",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And the share the relief itself explains on that baseline, by the slope a few \
                large districts cannot pull",
        pinned: 0.0638,
        tolerance: 0.0005,
        compute: |i| i.attribution_both.attributable().0,
    },
    Figure {
        key: "project/relief-attributable-share-at-its-widest",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The largest share any baseline and slope the corpus can defend attributes to the \
                relief — the FY2020 baseline read by least squares",
        pinned: 0.3938,
        tolerance: 0.0005,
        compute: |i| i.attribution_before.attributable().1,
    },
    Figure {
        key: "dispersion/island-local-revenue-per-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Kelleys Island Local SD's local revenue per pupil, FY2023 — four times the next \
                district in Ohio, and the whole of the break the corpus recorded at FY2023",
        pinned: 214_400.0,
        tolerance: 50.0,
        compute: |_| {
            dispersion::ohio_panel::panel()
                .iter()
                .find(|r| r.irn == "046797" && r.fiscal_year == 2023)
                .map_or(f64::NAN, |r| r.local_revenue / r.enrollment)
        },
    },
    Figure {
        key: "dispersion/equalization-band-narrowest",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The least of the local gap the state closes in any year from FY2012 to FY2024",
        pinned: 0.4002,
        tolerance: 0.0005,
        compute: |i| band(i).0,
    },
    Figure {
        key: "dispersion/equalization-band-widest",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "And the most, in the same thirteen years — the band the series does not leave",
        pinned: 0.4884,
        tolerance: 0.0005,
        compute: |i| band(i).1,
    },
    Figure {
        key: "dispersion/equalization-weighted-band-narrowest",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The least of the local gap the state closes in any year from FY2012 to FY2024, \
                with each quartile summed over its pupils rather than over its districts",
        pinned: 0.4520,
        tolerance: 0.0005,
        compute: |i| weighted_band(i).0,
    },
    Figure {
        key: "dispersion/equalization-weighted-band-widest",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "And the most, on the same reading \u{2014} a band half again as wide as the \
                unweighted one, and above it in every year",
        pinned: 0.5954,
        tolerance: 0.0005,
        compute: |i| weighted_band(i).1,
    },
    Figure {
        key: "dispersion/weighted-state-share-of-the-local-gap-fy2012",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The share of the local gap state aid closes on enrolled ADM in FY2012, the first \
                year of the window",
        pinned: 0.4661,
        tolerance: 0.0005,
        compute: |i| i.equalization[&2012].weighted_state_share(),
    },
    Figure {
        key: "dispersion/weighted-state-share-of-the-local-gap-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "And in FY2024, the last \u{2014} seven points higher, where the unweighted \
                reading of the same panel ends within a point and a half of where it began",
        pinned: 0.5355,
        tolerance: 0.0005,
        compute: |i| i.equalization[&2024].weighted_state_share(),
    },
    Figure {
        key: "dispersion/state-share-of-the-local-gap-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The share of the local gap state aid closes in FY2024, the last year the survey \
                reaches",
        pinned: 0.4390,
        tolerance: 0.0005,
        compute: |i| i.equalization[&2024].state_share(),
    },
    Figure {
        key: "regime-diff/poorest-quartile-at-the-millage-floor",
        owner: "crates/regime-diff",
        unit: Unit::Share,
        label: "The poorest quartile of Ohio districts sitting at the twenty-mill floor, TY2023, \
                where a reappraisal reaches revenue",
        // Not 0.4605: written as 46.1% that sits exactly on the corpus's rounding tolerance and
        // the phrase check fails on the last bit of the float.
        pinned: 0.46053,
        tolerance: 0.0005,
        compute: |i| i.incidence[0].at_the_floor,
    },
    Figure {
        key: "regime-diff/richest-quartile-at-the-millage-floor",
        owner: "crates/regime-diff",
        unit: Unit::Share,
        label: "And the richest quartile, which is where the corpus placed the reappraisal effect",
        pinned: 0.1250,
        tolerance: 0.0005,
        compute: |i| i.incidence[3].at_the_floor,
    },
    Figure {
        key: "regime-diff/poorest-quartile-local-revenue-growth",
        owner: "crates/regime-diff",
        unit: Unit::Share,
        label: "Median growth in local revenue per pupil, poorest quartile, FY2022 to FY2024",
        pinned: 0.2251,
        tolerance: 0.0005,
        compute: |i| i.incidence[0].local_growth,
    },
    Figure {
        key: "regime-diff/richest-quartile-local-revenue-growth",
        owner: "crates/regime-diff",
        unit: Unit::Share,
        label: "The same for the richest quartile, at half the rate",
        pinned: 0.1129,
        tolerance: 0.0005,
        compute: |i| i.incidence[3].local_growth,
    },
    Figure {
        key: "regime-diff/reappraisal-held-the-gap-down-by",
        owner: "crates/regime-diff",
        unit: Unit::Dollars,
        label: "How much wider the FY2024 quartile gap would be with the reappraisals removed and \
                every district left on its own quiet-year rate",
        pinned: 212.0,
        tolerance: 5.0,
        compute: |i| -i.reappraisal.attributable(),
    },
    Figure {
        key: "dispersion/local-revenue-gap-per-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The local revenue gap the two higher levels are read against — richest quartile \
                less poorest, per pupil, FY2022",
        pinned: 9_590.0,
        tolerance: 1.0,
        compute: |i| i.quartiles[3].local_per_pupil - i.quartiles[0].local_per_pupil,
    },
    Figure {
        key: "dispersion/state-closes-of-the-local-gap",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "How much of the local gap state equalization closes, per pupil, FY2022",
        pinned: 4_448.0,
        tolerance: 1.0,
        compute: |i| i.quartiles[0].state_per_pupil - i.quartiles[3].state_per_pupil,
    },
    Figure {
        key: "dispersion/federal-closes-of-the-local-gap",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "How much of the local gap the federal channel closes, per pupil, FY2022",
        pinned: 913.0,
        tolerance: 1.0,
        compute: |i| i.quartiles[0].federal_per_pupil - i.quartiles[3].federal_per_pupil,
    },
    Figure {
        key: "dispersion/state-share-of-the-local-gap",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "State equalization as a share of the local gap, FY2022",
        pinned: 0.46,
        tolerance: 0.005,
        compute: |i| {
            let q = &i.quartiles;
            (q[0].state_per_pupil - q[3].state_per_pupil)
                / (q[3].local_per_pupil - q[0].local_per_pupil)
        },
    },
    Figure {
        key: "dispersion/weighted-local-revenue-gap-per-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The local revenue gap between the richest and poorest quartiles on enrolled ADM, \
                FY2022 \u{2014} the same districts, summed over their pupils",
        pinned: 8_928.0,
        tolerance: 1.0,
        compute: |i| i.equalization[&2022].weighted_gap,
    },
    Figure {
        key: "dispersion/weighted-state-closes-of-the-local-gap",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "How much of that gap state equalization closes, per pupil, FY2022",
        pinned: 4_922.0,
        tolerance: 1.0,
        compute: |i| i.equalization[&2022].weighted_state_closes,
    },
    Figure {
        key: "dispersion/weighted-federal-closes-of-the-local-gap",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "And how much the federal channel closes, per pupil, FY2022",
        pinned: 792.0,
        tolerance: 1.0,
        compute: |i| i.equalization[&2022].weighted_federal_closes,
    },
    Figure {
        key: "dispersion/weighted-state-share-of-the-local-gap",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "State equalization as a share of the local gap on enrolled ADM, FY2022",
        pinned: 0.5513,
        tolerance: 0.0005,
        compute: |i| i.equalization[&2022].weighted_state_share(),
    },
    Figure {
        key: "dispersion/weighted-local-gap-left-open",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The part of the local gap neither higher level closes, per pupil, FY2022, on \
                enrolled ADM \u{2014} a quarter less than the unweighted reading leaves",
        pinned: 3_213.0,
        tolerance: 1.0,
        compute: |i| {
            let e = &i.equalization[&2022];
            e.weighted_gap - e.weighted_state_closes - e.weighted_federal_closes
        },
    },
    Figure {
        key: "dispersion/federal-share-of-the-local-gap",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The federal channel as a share of the local gap, FY2022",
        pinned: 0.095,
        tolerance: 0.0005,
        compute: |i| {
            let q = &i.quartiles;
            (q[0].federal_per_pupil - q[3].federal_per_pupil)
                / (q[3].local_per_pupil - q[0].local_per_pupil)
        },
    },
    Figure {
        key: "dispersion/local-gap-left-open",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The part of the local gap neither higher level closes, per pupil, FY2022",
        pinned: 4_229.0,
        tolerance: 1.0,
        compute: |i| {
            let q = &i.quartiles;
            (q[3].local_per_pupil - q[0].local_per_pupil)
                - (q[0].state_per_pupil - q[3].state_per_pupil)
                - (q[0].federal_per_pupil - q[3].federal_per_pupil)
        },
    },
    // The White Paper's own sensitivity table, both denominators. Magnitudes with the direction
    // in the key, per convention two — and the direction is the whole finding here: the published
    // measure CHANGES SIGN across the paper's three scenarios while the headcount one does not.
    Figure {
        key: "dispersion/published-estimate-negative-all-districts",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Performance Index against spending per weighted pupil, all rated districts \
                \u{2014} negative, and too small to have a direction",
        pinned: 0.015_450_670_9,
        tolerance: 0.000_01,
        compute: |i| i.sensitivity.published.all_districts.abs(),
    },
    Figure {
        key: "dispersion/published-estimate-negative-excluding-top-spender",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same less the single highest per-pupil spender \u{2014} still negative, and \
                a quarter the size",
        pinned: 0.004_216_665_8,
        tolerance: 0.000_01,
        compute: |i| i.sensitivity.published.excluding_top_spender.abs(),
    },
    Figure {
        key: "dispersion/published-estimate-positive-excluding-small-districts",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same less districts under 582 pupils \u{2014} and now POSITIVE. The paper \
                calls this range robustness; a measure that changes sign has none to report",
        pinned: 0.035_822_857_6,
        tolerance: 0.000_01,
        compute: |i| i.sensitivity.published.excluding_small_districts.abs(),
    },
    Figure {
        key: "dispersion/headcount-estimate-negative-all-districts",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same three scenarios on a headcount divisor: all rated districts",
        pinned: 0.336_524_675_8,
        tolerance: 0.000_01,
        compute: |i| i.sensitivity.headcount.all_districts.abs(),
    },
    Figure {
        key: "dispersion/headcount-estimate-negative-excluding-top-spender",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same on a headcount divisor, less the top spender \u{2014} the scenario \
                that moves the published measure most and this one least",
        pinned: 0.354_553_510_9,
        tolerance: 0.000_01,
        compute: |i| i.sensitivity.headcount.excluding_top_spender.abs(),
    },
    Figure {
        key: "dispersion/headcount-estimate-negative-excluding-small-districts",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Less the small districts \u{2014} the three move by 0.018 in total and never \
                leave the same conclusion, which is what stability looks like",
        pinned: 0.337_137_690_2,
        tolerance: 0.000_01,
        compute: |i| i.sensitivity.headcount.excluding_small_districts.abs(),
    },
    // The FY2010-FY2013 contraction, from `ohio_panel::trough`. Every one of these was published
    // under `[verified]` against a test that asserted a band around it — `close(share, 0.807,
    // 0.02)` — so the corpus and the crate could disagree indefinitely and both stay green. Four
    // of the nine did.
    Figure {
        key: "dispersion/trough-panel-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts the F-33 panel carries in BOTH FY2010 and FY2013 — the population a \
                change can be computed over, and smaller than either year alone",
        pinned: 610.0,
        tolerance: 0.0,
        compute: |i| i.trough.districts as f64,
    },
    Figure {
        key: "dispersion/trough-districts-falling",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "How many of them spent less per pupil in real terms in FY2013 than in FY2010",
        pinned: 490.0,
        tolerance: 0.0,
        compute: |i| i.trough.falling as f64,
    },
    Figure {
        key: "dispersion/trough-share-falling",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The same, as a share — the contraction was broad rather than a few districts cut \
                hard enough to move an average",
        pinned: 0.803_278_69,
        tolerance: 0.000_01,
        compute: |i| i.trough.falling_share,
    },
    Figure {
        key: "dispersion/trough-median-decline",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The median district's real decline over the window",
        pinned: 0.055_679_23,
        tolerance: 0.000_01,
        compute: |i| i.trough.median_decline,
    },
    Figure {
        key: "dispersion/trough-first-quartile-decline",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The first quartile's real decline",
        pinned: 0.090_901_61,
        tolerance: 0.000_01,
        compute: |i| i.trough.first_quartile_decline,
    },
    Figure {
        key: "dispersion/trough-weighted-decline",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Enrollment-weighted, which is the figure comparable to the Auditor's statewide \
                series — a different survey over a different entity set, same shape",
        pinned: 0.067_952_36,
        tolerance: 0.000_01,
        compute: |i| i.trough.weighted_decline,
    },
    // The negative result, as five correlations. Magnitudes, because prose writes `+0.029` and
    // `-0.186` and the numeral reader sees neither sign.
    Figure {
        key: "dispersion/trough-against-state-share",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "FY2010 state revenue share against the depth of the fall — the hypothesis this \
                refutes, and the one that should have held",
        pinned: 0.020_299_20,
        tolerance: 0.000_01,
        compute: |i| i.predictors.state_share.abs(),
    },
    Figure {
        key: "dispersion/trough-against-federal-share",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "FY2010 federal revenue share against the depth of the fall",
        pinned: 0.026_258_69,
        tolerance: 0.000_01,
        compute: |i| i.predictors.federal_share.abs(),
    },
    Figure {
        key: "dispersion/trough-against-local-share",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "FY2010 local revenue share against the depth of the fall",
        pinned: 0.024_392_39,
        tolerance: 0.000_01,
        compute: |i| i.predictors.local_share.abs(),
    },
    Figure {
        key: "dispersion/trough-against-log-enrolment",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Log enrollment against the depth of the fall — the strongest of the five, and \
                still far smaller than the spread it is trying to explain",
        pinned: 0.196_980_44,
        tolerance: 0.000_01,
        compute: |i| i.predictors.log_enrollment.abs(),
    },
    Figure {
        key: "dispersion/trough-against-prior-spending",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "FY2010 real spending per pupil against the depth of the fall, which is partly \
                mechanical: a district starting higher has more room to fall",
        pinned: 0.167_893_44,
        tolerance: 0.000_01,
        compute: |i| i.predictors.prior_spending.abs(),
    },
    Figure {
        key: "dispersion/trough-deepest-decile-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts in the worst tenth of the contraction",
        pinned: 61.0,
        tolerance: 0.0,
        compute: |i| i.decile.districts as f64,
    },
    Figure {
        key: "dispersion/trough-deepest-decile-decline",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Their mean real decline",
        pinned: 0.175_011_05,
        tolerance: 0.000_01,
        compute: |i| i.decile.mean_decline,
    },
    Figure {
        key: "dispersion/trough-deepest-decile-pupil-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The share of the panel's pupils they hold — which is why the deepest decile is a \
                tail rather than the story",
        pinned: 0.119_861_53,
        tolerance: 0.000_01,
        compute: |i| i.decile.pupil_share,
    },
    // ---- crates/foundation -------------------------------------------------------------------
    //
    // The input-year refresh, from `foundation::refresh`. `scenario/fsfp-input-year-refresh` is
    // the one scenario whose whole subject is a measurement rather than a policy dial, so its
    // incidence figures are the scenario.
    Figure {
        key: "foundation/refresh-panel-districts",
        owner: "crates/foundation",
        unit: Unit::Count,
        label: "Districts in the grade-band panel the refresh is measured over",
        pinned: 604.0,
        tolerance: 0.0,
        compute: |i| i.refresh_incidence.districts as f64,
    },
    Figure {
        key: "foundation/refresh-statewide-base-cost-increase",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "The statewide base cost increase from refreshing the classroom teacher salary \
                input to FY2024 — computed cost, before any state-share or guarantee reduction",
        pinned: 466_233_428.14,
        tolerance: 1.0,
        compute: |i| i.refresh_incidence.statewide_delta,
    },
    Figure {
        key: "foundation/refresh-average-per-pupil",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "The ADM-weighted average increase per pupil",
        pinned: 323.970_247_833,
        tolerance: 0.01,
        compute: |i| i.refresh_incidence.average_per_pupil,
    },
    Figure {
        key: "foundation/refresh-least-affected-per-pupil",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "The least-affected district's increase per pupil",
        pinned: 318.258_703_931,
        tolerance: 0.01,
        compute: |i| i.refresh_incidence.min_per_pupil,
    },
    Figure {
        key: "foundation/refresh-most-affected-per-pupil",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "The most-affected district's, which is about 1.4 times the least — with no \
                policy choice anywhere in the difference",
        pinned: 442.771_078_440,
        tolerance: 0.01,
        compute: |i| i.refresh_incidence.max_per_pupil,
    },
    Figure {
        key: "foundation/refresh-districts-at-the-special-teacher-minimum",
        owner: "crates/foundation",
        unit: Unit::Count,
        label: "Districts small enough that the six-teacher special minimum binds — the single \
                cause of the spread above",
        pinned: 155.0,
        tolerance: 0.0,
        compute: |i| i.refresh_incidence.special_minimum_binds as f64,
    },
    Figure {
        key: "foundation/refresh-per-pupil-where-the-minimum-binds",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "Their mean increase per pupil",
        pinned: 346.279_581_056,
        tolerance: 0.01,
        compute: |i| i.refresh_incidence.bound_mean_per_pupil,
    },
    Figure {
        key: "foundation/refresh-per-pupil-where-it-does-not",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "Everyone else's mean increase per pupil, which is the comparison that makes the \
                staffing minimum the cause rather than a correlate",
        pinned: 322.872_511_005,
        tolerance: 0.01,
        compute: |i| i.refresh_incidence.free_mean_per_pupil,
    },
    Figure {
        key: "foundation/fy2024-classroom-teacher-salary",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "The FY2024 statewide average classroom teacher salary — the year a refresh reads, \
                and the number the whole perturbation runs to",
        pinned: 73_777.08,
        tolerance: 0.0,
        compute: |_| foundation::FY2024_TEACHER_SALARY,
    },
    Figure {
        key: "foundation/fy2022-classroom-teacher-salary",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "The FY2022 reference salary it runs from, as the department's FY2027 calculator \
                carries it",
        pinned: 68_022.22,
        tolerance: 0.0,
        compute: |_| foundation::StatewideFactors::fy2027().teacher_salary,
    },
    // The same refresh on the department's published worked-example district, which is where the
    // scenario's incidence table comes from. `foundation::refresh_worked_example` is a library
    // function so that these are bindable at all: the run used to live only in an example, and
    // an example is reachable by no gate — which is how it went on flooring its incidence at the
    // FY2022 5% minimum over an FY2026-FY2027 horizon. See #412.
    Figure {
        key: "foundation/refresh-worked-example-frozen-per-pupil",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "Base cost per pupil on the worked example, priced at the FY2022 inputs H.B. 96 \
                carries forward",
        pinned: 8_198.404_992_881,
        tolerance: 0.01,
        compute: |i| i.refresh_worked_example.frozen_per_pupil,
    },
    Figure {
        key: "foundation/refresh-worked-example-refreshed-per-pupil",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "And on the FY2024 teacher salary, which is the only term the refresh moves",
        pinned: 8_529.547_941_616,
        tolerance: 0.01,
        compute: |i| i.refresh_worked_example.refreshed_per_pupil,
    },
    Figure {
        key: "foundation/refresh-worked-example-floor-binds-frozen",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "Local capacity per pupil above which the 10% minimum state share binds before \
                the refresh — the bottom of the band that straddles the floor",
        pinned: 7_378.564_493_593,
        tolerance: 0.01,
        compute: |i| i.refresh_worked_example.floor_binds_above_frozen,
    },
    Figure {
        key: "foundation/refresh-worked-example-floor-binds-refreshed",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "And after it, which is the top of that band — the floor is a share OF base cost \
                per pupil, so a refresh moves it",
        pinned: 7_676.593_147_455,
        tolerance: 0.01,
        compute: |i| i.refresh_worked_example.floor_binds_above_refreshed,
    },
    Figure {
        key: "foundation/refresh-worked-example-straddling-band-width",
        owner: "crates/foundation",
        unit: Unit::Dollars,
        label: "How wide that band is in capacity per pupil, which is what the published \
                incidence grid stepped over",
        pinned: 298.028_653_862,
        tolerance: 0.01,
        compute: |i| i.refresh_worked_example.straddling_band_width(),
    },
    Figure {
        key: "foundation/refresh-worked-example-captured-at-band-midpoint",
        owner: "crates/foundation",
        unit: Unit::Share,
        label: "The share of the increase a district at the band's midpoint captures — strictly \
                between the floor rate and 100%, which is why the transition is a gradient",
        pinned: 0.55,
        tolerance: 0.000_01,
        compute: |i| i.refresh_worked_example.captured_at_band_midpoint,
    },
    // ---- crates/scenario-delta ---------------------------------------------------------------
    //
    // Who a base cost increase does NOT reach, which is the half of the answer the scenario
    // exists to state. The corpus published a decomposition that summed correctly and disagreed
    // with the crate in both terms: 242 unmoved and 52 lifted off against 253 and 41.
    Figure {
        key: "scenario-delta/refresh-districts-unmoved",
        owner: "crates/scenario-delta",
        unit: Unit::Count,
        label: "Districts a base cost increase of the department's own size does not move at \
                all, because the guarantee pays them under both policies",
        pinned: 253.0,
        tolerance: 0.0,
        compute: |i| i.refresh_reach.total().reach.unmoved as f64,
    },
    Figure {
        key: "scenario-delta/refresh-districts-lifted-off",
        owner: "crates/scenario-delta",
        unit: Unit::Count,
        label: "Guaranteed districts an increase this size lifts off the guarantee and onto the \
                formula — the mechanism by which a large enough increase shrinks the guarantee",
        pinned: 41.0,
        tolerance: 0.0,
        compute: |i| i.refresh_reach.total().reach.lifted_off as f64,
    },
    Figure {
        key: "scenario-delta/refresh-districts-gaining",
        owner: "crates/scenario-delta",
        unit: Unit::Count,
        label: "Districts whose aid actually rises",
        pinned: 356.0,
        tolerance: 0.0,
        compute: |i| i.refresh_reach.total().reach.gainers as f64,
    },
    Figure {
        key: "scenario-delta/refresh-adm-share-unmoved",
        owner: "crates/scenario-delta",
        unit: Unit::Share,
        label: "The share of Ohio's modeled enrollment held by the districts an increase does \
                not reach — the figure that says whether the unmoved count is a large fact",
        pinned: 0.430_474_04,
        tolerance: 0.000_01,
        compute: |i| {
            let unmoved = i.refresh_reach.aggregate(|d| !d.moved());
            unmoved.adm / i.refresh_reach.total().adm
        },
    },
    // ---- crates/project ----------------------------------------------------------------------
    // The Census F-33 state table. `litigation/derolph-i-1997` rests its central comparative
    // claim on these, and `revenue-stream/esser` and `title-i` on the federal three — which is
    // why they were the two nodes that had cited the wrong F-33 panel for them.
    //
    // Ohio's *rank* is not here, and the omission is the mechanism working rather than a gap.
    // The corpus writes ranks as ordinals — `seventh highest of fifty-one`, `25th of 51` — and
    // `numerals()` reads neither: a spelled-out ordinal has no digits, and the `th` of `25th`
    // defeats the token boundary that stops `65 more` reading as sixty-five million. A rank is
    // therefore a claim this gate cannot hold, and `.yidam/corpus/README.md` says so rather than
    // this file exporting a figure nothing can bind.
    Figure {
        key: "dispersion/ohio-local-share-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Ohio's local share of school revenue, FY2022, on the Census Bureau's definitions",
        pinned: 0.5177,
        tolerance: 0.0001,
        compute: |i| ohio(i).local_share(),
    },
    Figure {
        key: "dispersion/national-local-share-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The national local share of school revenue, FY2022",
        pinned: 0.4335,
        tolerance: 0.0001,
        compute: |i| national_share(i, |s| s.local_revenue),
    },
    Figure {
        key: "dispersion/ohio-state-share-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Ohio's state share of school revenue, FY2022",
        pinned: 0.3436,
        tolerance: 0.0001,
        compute: |i| ohio(i).state_share(),
    },
    Figure {
        key: "dispersion/national-state-share-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The national state share of school revenue, FY2022",
        pinned: 0.4341,
        tolerance: 0.0001,
        compute: |i| national_share(i, |s| s.state_revenue),
    },
    Figure {
        key: "dispersion/ohio-spending-per-pupil-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Ohio's current spending per pupil, FY2022, on the Bureau's own enrollment count",
        pinned: 14_923.0,
        tolerance: 1.0,
        compute: |i| ohio(i).spending_per_pupil(),
    },
    Figure {
        key: "dispersion/national-spending-per-pupil-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "National current spending per pupil, FY2022",
        pinned: 15_801.0,
        tolerance: 1.0,
        compute: |i| national_per_pupil(i, |s| s.current_spending),
    },
    Figure {
        key: "dispersion/ohio-federal-share-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Ohio's federal share of school revenue, FY2022 — the peak of pandemic relief",
        pinned: 0.1387,
        tolerance: 0.0001,
        compute: |i| ohio(i).federal_share(),
    },
    Figure {
        key: "dispersion/national-federal-share-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The national federal share of school revenue, FY2022",
        pinned: 0.1324,
        tolerance: 0.0001,
        compute: |i| national_share(i, |s| s.federal_revenue),
    },
    Figure {
        key: "dispersion/ohio-federal-revenue-per-pupil-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Ohio's federal revenue per pupil, all federal sources, FY2022",
        pinned: 2_466.0,
        tolerance: 1.0,
        compute: |i| {
            let oh = ohio(i);
            oh.federal_revenue * 1_000.0 / oh.enrollment
        },
    },
    Figure {
        key: "dispersion/national-federal-revenue-per-pupil-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "National federal revenue per pupil, all federal sources, FY2022",
        pinned: 2_493.0,
        tolerance: 1.0,
        compute: |i| national_per_pupil(i, |s| s.federal_revenue),
    },
    // `doctrine/equity`, which is the node the whole crate operationalizes. Every one of these
    // was computed inside `tests/cupp_fy24.rs` on a parser that test declared privately until
    // #157; they are the clearest case of the constraint #158 was filed about.
    //
    // The two correlations are exported as **magnitudes**, with the direction in the key. Prose
    // writes them `−0.549` and `+0.630`, and `numerals()` does not read a sign — so a figure
    // pinned at `-0.549` could not be bound to the sentence that states it without the check
    // ignoring the one thing #120 was about.
    Figure {
        key: "dispersion/operating-expenditure-median",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Median operating expenditure per pupil, FY2024",
        pinned: 15_646.0,
        tolerance: 1.0,
        compute: |i| operating_dispersion(i).median,
    },
    Figure {
        key: "dispersion/operating-expenditure-coefficient-of-variation",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Coefficient of variation of operating expenditure per pupil, FY2024",
        pinned: 0.2016,
        tolerance: 0.0005,
        compute: |i| operating_dispersion(i).coefficient_of_variation,
    },
    // What moved at FY2016. Every figure here is on `dispersion::fy2016::BASIS` — gross of the
    // community-school deduct in both eras — because the published column is not one quantity
    // across that year. The correlations are exported as magnitudes with the direction in the
    // key, per this manifest's convention.
    Figure {
        key: "dispersion/fy2016-step-against-total-valuation-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The FY2016 move in state revenue per pupil against log total assessed value \
                \u{2014} negative, and the strongest correlate of it",
        pinned: 0.2691,
        tolerance: 0.0005,
        compute: |i| {
            let steps: Vec<f64> = i.fy2016.districts.iter().map(|d| d.step).collect();
            let value: Vec<f64> = i
                .fy2016
                .districts
                .iter()
                .map(|d| d.total_valuation.ln())
                .collect();
            dispersion::wealth_neutrality(&value, &steps)
                .expect("paired")
                .correlation
                .abs()
        },
    },
    Figure {
        key: "dispersion/fy2016-step-against-industrial-share",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "And against industrial property share \u{2014} positive, which is the wrong sign \
                for a tangible personal property reading",
        pinned: 0.1175,
        tolerance: 0.0005,
        compute: |i| fy2016_step_against(i, |d| d.industrial_share),
    },
    Figure {
        key: "dispersion/fy2016-step-against-mineral-share-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "And against mineral property share \u{2014} negative, the opposite sign to \
                industrial, which is what a summed business share averages away",
        pinned: 0.0321,
        tolerance: 0.0005,
        compute: |i| fy2016_step_against(i, |d| d.mineral_share).abs(),
    },
    Figure {
        key: "dispersion/fy2016-step-against-public-utility-share-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "And against public utility property share \u{2014} the largest of the three \
                classes by value and the third sign of three",
        pinned: 0.0159,
        tolerance: 0.0005,
        compute: |i| fy2016_step_against(i, |d| d.public_utility_share).abs(),
    },
    Figure {
        key: "dispersion/fy2016-step-against-summed-business-share",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The three business classes added together \u{2014} a near-zero that is a \
                cancellation of the three above rather than an absence",
        pinned: 0.0164,
        tolerance: 0.0005,
        compute: |i| fy2016_step_against(i, dispersion::fy2016::District::summed_business_share),
    },
    Figure {
        key: "dispersion/fy2016-step-lowest-valuation-quintile",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Mean FY2016 move for the fifth of districts with the smallest total assessed value",
        pinned: 0.2679,
        tolerance: 0.0005,
        compute: |i| i.fy2016.by_valuation[0],
    },
    Figure {
        key: "dispersion/fy2016-step-highest-valuation-quintile",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "And for the fifth with the largest",
        pinned: 0.1060,
        tolerance: 0.0005,
        compute: |i| i.fy2016.by_valuation[4],
    },
    Figure {
        key: "dispersion/fy2016-step-total-valuation-coefficient-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Log total assessed value against the FY2016 move, standardized, holding wealth \
                per pupil and disadvantage \u{2014} negative",
        pinned: 0.1994,
        tolerance: 0.0005,
        compute: |i| i.fy2016.model.standardized[0].abs(),
    },
    Figure {
        key: "dispersion/fy2016-step-wealth-per-pupil-coefficient-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Wealth per pupil in the same model \u{2014} negative, and two thirds the size",
        pinned: 0.1204,
        tolerance: 0.0005,
        compute: |i| i.fy2016.model.standardized[1].abs(),
    },
    // Whether the performance supplement moves a district's position, which the node that
    // measured its gradient recorded as open.
    Figure {
        key: "project/performance-supplement-districts-moved",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose place in the order of state support per pupil changes when the \
                performance supplement is removed, of 609",
        pinned: 370.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::supplement_reach::rank_moves().0 as f64,
    },
    Figure {
        key: "project/performance-supplement-mean-rank-move",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "And how far the average district moves, in places",
        pinned: 1.0673,
        tolerance: 0.0005,
        compute: |_| project::supplement_reach::rank_moves().1,
    },
    Figure {
        key: "project/performance-supplement-quintile-crossings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the supplement carries across a quintile boundary of state aid per pupil",
        pinned: 4.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::supplement_reach::quintile_crossings().len() as f64,
    },
    Figure {
        key: "project/state-aid-dispersion-with-supplement",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Coefficient of variation of state support per pupil across Ohio's districts",
        pinned: 0.5242,
        tolerance: 0.0005,
        compute: |_| project::supplement_reach::dispersion().0,
    },
    Figure {
        key: "project/state-aid-dispersion-without-supplement",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same with the performance supplement removed \u{2014} wider, so the \
                supplement narrows Ohio's equalization rather than widening it",
        pinned: 0.5281,
        tolerance: 0.0005,
        compute: |_| project::supplement_reach::dispersion().1,
    },
    Figure {
        key: "project/performance-supplement-share-of-least-poor-aid",
        owner: "crates/project",
        // Under this manifest's share floor, like its pair below: the prose bound to it carries
        // the bare numeral and no per-cent sign.
        unit: Unit::Ratio,
        label: "The supplement as a share of the state aid the least-poor quartile of districts \
                already receives",
        pinned: 0.011408,
        tolerance: 0.0005,
        compute: |_| project::supplement_reach::relative_to_aid()[0],
    },
    Figure {
        key: "project/performance-supplement-share-of-poorest-aid",
        owner: "crates/project",
        // Under this manifest's share floor, so the prose bound to it carries no per-cent sign.
        unit: Unit::Ratio,
        label: "And of the aid the poorest quartile receives \u{2014} a fifth as much, against a \
                per-pupil gradient of 2.56",
        pinned: 0.002173,
        tolerance: 0.0005,
        compute: |_| project::supplement_reach::relative_to_aid()[3],
    },
    Figure {
        key: "project/guaranteed-districts-paid-a-supplement",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts on the guarantee that are paid a performance supplement on top of it, \
                of 294 \u{2014} the supplement is line [O] and the guarantee is computed on [H]",
        pinned: 217.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::supplement_reach::paid_on_the_guarantee().1 as f64,
    },
    // The Catalog of Budget Line Items' other clause: which Revised Code chapter authorises a line
    // this biennium, which changes where the establishing act does not.
    Figure {
        key: "project/evidence-based-model-line-items",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Line items of the state budget authorized under R.C. 3306, the Evidence-Based \
                Model's chapter, across eighteen editions of the Catalog",
        pinned: 1.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| {
            let under = project::ledger::line_origins::lines_under("3306");
            let mut alis: Vec<String> = under.into_values().flatten().collect();
            alis.sort();
            alis.dedup();
            alis.len() as f64
        },
    },
    Figure {
        key: "project/evidence-based-model-editions",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And the editions it appears in, which are FY2009, FY2010 and FY2011",
        pinned: 3.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::ledger::line_origins::lines_under("3306").len() as f64,
    },
    Figure {
        key: "project/chapter-3317-line-items-before-the-model",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Line items authorized under R.C. 3317 in the 2006 edition, before the model",
        pinned: 10.0,
        tolerance: 0.0,
        compute: |_| chapter_lines(2006),
    },
    Figure {
        key: "project/chapter-3317-line-items-under-the-model",
        owner: "crates/project",
        unit: Unit::Count,
        label: "In the 2009 edition, its first, which is the same count as each of its three",
        pinned: 6.0,
        tolerance: 0.0,
        compute: |_| chapter_lines(2009),
    },
    Figure {
        key: "project/chapter-3317-line-items-now",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And in the 2025 edition, under the Fair School Funding Plan",
        pinned: 13.0,
        tolerance: 0.0,
        compute: |_| chapter_lines(2025),
    },
    Figure {
        key: "project/scholarship-line-establishing-span",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Years between the oldest and newest establishing acts of the five line items that \
                pay Ohio's foundation aid and its scholarships",
        pinned: 42.0,
        tolerance: 0.0,
        compute: |_| {
            let convened = project::ledger::line_origins::convened;
            f64::from(convened(133)) - f64::from(convened(112))
        },
    },
    Figure {
        key: "project/deduction-per-pupil-fall-through-the-gap",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How far the per-pupil amount a district is charged for a pupil it does not teach \
                fell across the four years Ohio had no statewide base cost per pupil",
        pinned: 79.0,
        tolerance: 0.01,
        compute: |_| {
            let first = 5_732.0;
            let last = project::base_cost::DEDUCTION
                .last()
                .and_then(|row| row.stated.dollars)
                .expect("the deduction series ends with an amount");
            first - last
        },
    },
    Figure {
        key: "project/deduction-per-pupil-real-fall-through-the-gap-negative",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And the same fall in constant dollars, across four years in which the formula had \
                no price for a pupil and prices rose anyway",
        pinned: 0.089_008_069_370_486_44,
        tolerance: 0.000_001,
        compute: |_| -project::base_cost::deduction_real_change(),
    },
    // The statewide scalars both calculators state once. Several `parameter` nodes said no
    // prior-year value was held; two years of the calculator were in the cache.
    Figure {
        key: "project/calculator-scalars-that-held",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Statewide scalars in the funding calculator that are the same number in FY2026 \
                and FY2027 \u{2014} every weight and every base cost among them",
        pinned: 25.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::prior_model::scalars_that_moved().1.len() as f64,
    },
    Figure {
        key: "project/calculator-scalars-that-moved",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And the ones that differ, every one of them downstream of a count or a valuation",
        pinned: 10.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::prior_model::scalars_that_moved().0.len() as f64,
    },
    Figure {
        key: "project/base-funding-supplement-per-pupil-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The base funding supplement's per-pupil rate in the FY2026 model, against $40 in \
                the FY2027 one",
        pinned: 27.0,
        tolerance: 0.01,
        compute: |_| scalar_at("base_funding_supplement_per_pupil", 2026),
    },
    Figure {
        key: "project/enrolment-growth-supplement-per-pupil-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the enrollment growth supplement's, against $250 a year later",
        pinned: 225.0,
        tolerance: 0.01,
        compute: |_| scalar_at("enrolment_growth_supplement_per_pupil", 2026),
    },
    Figure {
        key: "project/performance-supplement-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The performance supplement's per-pupil rate, which is the same in both years the \
                calculator can be read for",
        pinned: 13.0,
        tolerance: 0.01,
        compute: |_| scalar_at("performance_supplement_per_pupil", 2027),
    },
    Figure {
        key: "project/preschool-proration-factor-fy2026",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The preschool special education proration factor in the FY2026 model, which is \
                that year's appropriation over that year's demand",
        pinned: 0.968_538_11,
        tolerance: 0.000_000_1,
        compute: |_| {
            project::prior_model::preschool_proration(2026)
                .expect("FY2026 is in the scalar fixture")
                .0
        },
    },
    Figure {
        key: "project/preschool-proration-implied-fy2027",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "What the same arithmetic gives for FY2027, where the program's demand is below \
                its appropriation and no proration arises",
        pinned: 1.004_886_704_582_321_3,
        tolerance: 0.000_001,
        compute: |_| {
            project::prior_model::preschool_proration(2027)
                .expect("FY2027 is in the scalar fixture")
                .1
        },
    },
    Figure {
        key: "project/preschool-headroom-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How far preschool special education falls short of its FY2027 appropriation \
                after the factor the calculator applies",
        pinned: 5_568_648.27,
        tolerance: 0.01,
        compute: |_| {
            let (paid, appropriated) =
                project::prior_model::preschool_headroom(2027).expect("FY2027 is in the fixture");
            appropriated - paid
        },
    },
    // R.C. 3317.017(A)(4)'s two statewide constants. Both were recorded in the corpus as the
    // department's to publish and nobody else's to derive — the benchmark as outright
    // discretionary — on the strength of one reconstruction run against the wrong income column.
    // Both are functions of the panel's federal median income, and both reproduce exactly.
    Figure {
        key: "local-capacity/statewide-median-income-fy2027",
        owner: "crates/local-capacity",
        unit: Unit::Dollars,
        label: "The median of the 609 district median federal incomes, which R.C. \
                3317.017(A)(4)(a) makes the denominator of every district's income ratio",
        pinned: 54_546.637_5,
        tolerance: 0.000_1,
        compute: |_| {
            let medians: Vec<f64> = project::panel::panel()
                .iter()
                .filter_map(|r| r.median_income)
                .collect();
            local_capacity::statewide_median_income(&medians).expect("the panel has districts")
        },
    },
    Figure {
        key: "local-capacity/benchmark-ratio-fy2027",
        owner: "crates/local-capacity",
        unit: Unit::Ratio,
        label: "The fortieth-highest district income ratio, which tops out the capacity rate \
                scale — a rank under R.C. 3317.017(A)(4)(c), not a number anybody sets",
        pinned: 1.465_036_364_5,
        tolerance: 0.000_000_01,
        compute: |_| {
            let medians: Vec<f64> = project::panel::panel()
                .iter()
                .filter_map(|r| r.median_income)
                .collect();
            let statewide =
                local_capacity::statewide_median_income(&medians).expect("the panel has districts");
            local_capacity::benchmark_ratio(&medians, statewide).expect("609 districts")
        },
    },
    // The two clocks the Fair School Funding Plan runs on, measured over the one interval the
    // department has published two models for.
    Figure {
        key: "project/capacity-per-pupil-rise-fy2026-to-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the median district's per-pupil local capacity gains between the department's \
                FY2026 model and its FY2027 one",
        pinned: 472.440_7,
        tolerance: 0.01,
        compute: |_| project::prior_model::median_change(project::prior_model::Quantity::CapacityPerPupil).0,
    },
    Figure {
        key: "project/base-cost-per-pupil-rise-fy2026-to-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what its base cost per pupil gains over the same interval, with the cost \
                inputs held at FY2022 by act",
        pinned: 4.11,
        tolerance: 0.01,
        compute: |_| project::prior_model::median_change(project::prior_model::Quantity::BaseCostPerPupil).0,
    },
    Figure {
        key: "project/state-share-fall-fy2026-to-fy2027-negative",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The fall in the median district's state share of its base cost across that one \
                year, in percentage points",
        // Percentage points rather than a share, because that is the quantity: the difference of
        // two shares is not one. Written bare in prose for the same reason — a `%` beside it
        // would read as the relative fall, which is 8.57% and a different number.
        pinned: 4.112_500_000_000_002,
        tolerance: 0.000_1,
        compute: |_| project::prior_model::state_share_fall().0 * 100.0,
    },
    Figure {
        key: "project/districts-whose-state-share-fell",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose published state share of the base cost is lower in the FY2027 \
                model than in the FY2026 one, of 609",
        pinned: 540.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::prior_model::state_share_fall().1 as f64,
    },
    Figure {
        key: "project/median-state-share-fy2026",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The median district's published state share of its base cost in the FY2026 model",
        pinned: 0.414_003_3,
        tolerance: 0.000_001,
        compute: |_| project::prior_model::median_state_share().0,
    },
    Figure {
        key: "project/median-state-share-fy2027",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And in the FY2027 model, one year later",
        pinned: 0.360_033_2,
        tolerance: 0.000_001,
        compute: |_| project::prior_model::median_state_share().1,
    },
    Figure {
        key: "project/median-state-share-holding-capacity-still",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What the FY2027 median would be if local capacity had stayed at its FY2026 value \
                and only the base cost had moved",
        pinned: 0.412_330_774_574_220_24,
        tolerance: 0.000_001,
        compute: |_| project::prior_model::holding_capacity_still().1,
    },
    Figure {
        key: "project/aggregate-state-share-fy2026",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The state's share of the aggregate cost of Ohio's schools in the FY2026 model",
        pinned: 0.353_501_488_959_158_7,
        tolerance: 0.000_001,
        compute: |_| project::prior_model::aggregate_state_share().0,
    },
    Figure {
        key: "project/aggregate-state-share-fy2027",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And in the FY2027 model, one year later",
        pinned: 0.315_236_926_209_692_4,
        tolerance: 0.000_001,
        compute: |_| project::prior_model::aggregate_state_share().1,
    },
    Figure {
        key: "project/districts-at-the-minimum-state-share-fy2026",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the 10% minimum state share bound for in the FY2026 model, against 138 \
                a year later",
        pinned: 105.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::prior_model::at_the_floor().0 as f64,
    },
    Figure {
        key: "project/districts-that-fell-onto-the-minimum-state-share",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the minimum state share did not bind for in FY2026 and does in FY2027",
        pinned: 33.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::prior_model::fell_onto_the_floor().len() as f64,
    },
    Figure {
        key: "project/dpia-statewide-percentage-fy2026",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The statewide economically disadvantaged percentage the FY2026 model indexes each \
                district against",
        pinned: 0.565_990_245,
        tolerance: 0.000_001,
        compute: |_| project::prior_model::dpia_statewide_percentage().0,
    },
    Figure {
        key: "project/dpia-fall-fy2026-to-fy2027-negative",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far statewide disadvantaged pupil impact aid falls between the two models",
        pinned: 0.075_007_075_000_666_72,
        tolerance: 0.000_001,
        compute: |_| {
            let (before, after) = project::prior_model::dpia_total();
            1.0 - after / before
        },
    },
    Figure {
        key: "project/directly-certified-adm-fall-fy2026-to-fy2027-negative",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far the median district's directly certified count falls between the two \
                models, under the same label in both",
        pinned: 0.167_988_742_540_178_7,
        tolerance: 0.000_001,
        compute: |_| {
            -project::prior_model::median_change(
                project::prior_model::Quantity::DirectlyCertifiedAdm,
            )
            .1
        },
    },
    // The counts the plan multiplies, both published models. Four nodes read a vintage off a
    // column header -- `Category 1 Career Tech FTE-FY21` -- and the header is four years stale.
    // The scale targeted assistance equalises to, and the second pair of medians beside it.
    Figure {
        key: "project/median-weighted-wealth-rise",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far statewide median weighted wealth moves between the two published models \
                \u{2014} the quantity targeted assistance equalizes to",
        pinned: 0.082_314_914_960_079_92,
        tolerance: 0.000_001,
        compute: |_| {
            scalar_at("median_weighted_wealth", 2027) / scalar_at("median_weighted_wealth", 2026)
                - 1.0
        },
    },
    Figure {
        key: "project/median-weighted-wealth-per-pupil-rise",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And the per-pupil median, which the capacity and wealth tiers are both charged \
                against",
        pinned: 0.092_254_802_666_704_72,
        tolerance: 0.000_001,
        compute: |_| {
            scalar_at("median_weighted_wealth_per_pupil", 2027)
                / scalar_at("median_weighted_wealth_per_pupil", 2026)
                - 1.0
        },
    },
    // Four years of the department's enrolled ADM, and what the fourth one buys.
    Figure {
        key: "project/adm-growth-persistence",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How much of a district's enrollment growth rate carries into the next year, \
                FY2025 to FY2026 \u{2014} the quantity the projection's damping parameterizes",
        pinned: 0.341_205,
        tolerance: 0.000_01,
        compute: |_| project::counts::adm_persistence()[1].2,
    },
    Figure {
        key: "project/adm-growth-persistence-earlier-window",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same correlation one year earlier, on the consistent series",
        pinned: 0.327_930,
        tolerance: 0.000_01,
        compute: |_| project::counts::adm_persistence()[0].2,
    },
    Figure {
        key: "project/adm-fy2023-columns-that-disagree",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts where the growth supplement's FY2023 enrolled ADM differs from the base \
                cost window's \u{2014} two columns of one workbook under one name",
        pinned: 608.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| {
            let base_cost = project::counts::adm_history();
            let base_cost = base_cost.get(&2023).cloned().unwrap_or_default();
            i.panel
                .iter()
                .filter(|record| {
                    base_cost.get(&record.irn).is_some_and(|ours| {
                        (ours - record.supplements.adm_fy23).abs() >= 1e-9
                    })
                })
                .count() as f64
        },
    },
    Figure {
        key: "project/adm-fy2025-restated-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose FY2025 enrolled ADM the department restated between its two \
                published models \u{2014} of 611, and by at most a third of a per cent",
        pinned: 140.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| {
            let restated = project::counts::adm_restatement(2025).expect("both models publish it");
            (restated.paired - restated.identical) as f64
        },
    },
    Figure {
        key: "project/english-learner-count-districts-changed",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose English learner count differs between the two published models, \
                under the column header that calls the count FY2021",
        pinned: 512.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| {
            let (before, after) = (
                project::counts::year(2026),
                project::counts::year(2027),
            );
            before
                .iter()
                .filter(|(irn, earlier)| {
                    after
                        .get(*irn)
                        .is_some_and(|later| later.english_learner != earlier.english_learner)
                })
                .count() as f64
        },
    },
    Figure {
        key: "project/english-learner-category-one-fall-negative",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far the most recently arrived English learners fall between the two models \
                \u{2014} a cohort aging through the taper, not a file nobody refreshed",
        pinned: 0.219_738_035_205_238_6,
        tolerance: 0.000_001,
        compute: |_| -project::counts::stability(project::counts::Series::EnglishLearner(1)).change(),
    },
    Figure {
        key: "project/english-learner-composition-losers",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose English learner headcount held or grew between the two models \
                and whose weighted count fell anyway \u{2014} the taper, not the population",
        pinned: 46.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::counts::composition_losers().0 as f64,
    },
    Figure {
        key: "project/career-technical-count-districts-unchanged",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts carrying an identical career-technical FTE across the two models \
                \u{2014} stable, which is not the same as held",
        pinned: 559.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| {
            let (before, after) = (
                project::counts::year(2026),
                project::counts::year(2027),
            );
            before
                .iter()
                .filter(|(irn, earlier)| {
                    after
                        .get(*irn)
                        .is_some_and(|later| later.career_technical == earlier.career_technical)
                })
                .count() as f64
        },
    },
    Figure {
        key: "project/career-technical-fte-statewide-fy2027",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Career-technical full-time equivalents statewide in the FY2027 model, against \
                28,558 in the FY2026 one",
        pinned: 28_641.919_504,
        tolerance: 0.001,
        compute: |_| {
            project::counts::year(2027)
                .values()
                .map(|row| row.career_technical.iter().sum::<f64>())
                .sum()
        },
    },
    Figure {
        key: "project/school-building-count-districts-unchanged",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose school building count is identical across the two models \
                \u{2014} every one of them, and the only column on the sheet that manages it",
        pinned: 611.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| {
            project::counts::stability(project::counts::Series::SchoolBuildings).unchanged as f64
        },
    },
    // The parameter the corpus calls the most consequential number in Ohio school funding, read
    // off twelve committed greenbooks and put through the deflator this workspace has had all
    // along. Every real figure is in FY2026 dollars, the last June the Bureau has published.
    Figure {
        key: "project/base-cost-real-peak",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The most Ohio's statewide base cost per pupil has ever been worth, in FY2026 \
                dollars, which it reached in FY2003",
        pinned: 8_996.888_666_303_757,
        tolerance: 0.01,
        compute: |_| project::base_cost::peak().1,
    },
    Figure {
        key: "project/base-cost-nominal-rise-since-fy2002",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far the statewide base cost per pupil rises from FY2002 to FY2026 in the \
                dollars of each year",
        pinned: 0.712_089_738_263_398_4,
        tolerance: 0.000_001,
        compute: |_| base_cost_growth(2002, 2026).0,
    },
    Figure {
        key: "project/base-cost-real-fall-since-fy2002-negative",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And how far it falls across the same span once the change in prices is removed",
        pinned: 0.077_696_962_696_479_19,
        tolerance: 0.000_001,
        compute: |_| -base_cost_growth(2002, 2026).1,
    },
    Figure {
        key: "project/base-cost-years-with-no-statewide-amount",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Fiscal years in which Ohio's formula has no statewide base cost per pupil at all, \
                which are FY2010 through FY2013",
        pinned: 4.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::base_cost::gap().len() as f64,
    },
    Figure {
        key: "project/base-cost-real-fall-across-the-gap-negative",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How much less the base cost per pupil was worth when it returned in FY2014 than \
                when it was abandoned in FY2009",
        pinned: 0.092_978_668_972_085_07,
        tolerance: 0.000_001,
        compute: |_| -base_cost_growth(2009, 2014).1,
    },
    Figure {
        key: "project/base-cost-opportunity-grant-era-real-fall-negative",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The real fall in the opportunity grant's formula amount from FY2014 to FY2021, \
                across which the printed figure rose every year",
        pinned: 0.080_766_982_747_163_98,
        tolerance: 0.000_001,
        compute: |_| -base_cost_growth(2014, 2021).1,
    },
    Figure {
        key: "project/base-cost-fy2024-amount-in-fy2026-dollars",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the FY2024 statewide average base cost per pupil, which two acts have frozen \
                through FY2027, is worth in FY2026 dollars",
        pinned: 8_760.825_603_564_892,
        tolerance: 0.01,
        compute: |_| base_cost_freeze().0,
    },
    Figure {
        key: "project/base-cost-freeze-shortfall-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the gap between that and the frozen amount the formula actually pays in \
                FY2026, per pupil",
        pinned: 518.825_603_564_892,
        tolerance: 0.01,
        compute: |_| {
            let (restated, paid, _) = base_cost_freeze();
            restated - paid
        },
    },
    Figure {
        key: "project/base-cost-fy2022-estimate-miss",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far the Legislative Service Commission's estimate of the FY2022 statewide \
                average was below the amount the year produced",
        pinned: 0.020_827_547_903_360_178,
        tolerance: 0.000_001,
        compute: |_| {
            let year = project::base_cost::year(2022).expect("FY2022 is in the series");
            let estimate = year.stated.dollars.expect("an estimate is an amount");
            project::base_cost::nominal(2022).expect("FY2022 has an amount") / estimate - 1.0
        },
    },
    // The metric Ohio publishes twice. Every figure on `dispersion::valuation::TAX_YEAR`, because
    // the node that published them first did not fix a year and the table came out three.
    Figure {
        key: "dispersion/valuation-numerator-agreement",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts on which the Department of Taxation's total taxable value and the \
                District Profile Report's valuation per pupil reproduce each other exactly, of 606",
        pinned: 606.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| dispersion::valuation::numerators_agree().0 as f64,
    },
    Figure {
        key: "dispersion/valuation-agreement-within-two-per-cent",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "And districts whose two published per-pupil figures agree within 2% \u{2014} the \
                numerators are identical, so the rest is the pupil count",
        pinned: 63.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| dispersion::valuation::agreement().0 as f64,
    },
    Figure {
        key: "dispersion/valuation-median-enrolled",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Median assessed valuation per pupil on the count of children a district teaches",
        pinned: 248_096.51,
        tolerance: 0.01,
        compute: |_| dispersion::valuation::medians().0,
    },
    Figure {
        key: "dispersion/valuation-median-resident",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "And on the count of children resident in it \u{2014} six per cent apart at the \
                median, and more than two to one in the districts that matter",
        pinned: 233_319.65,
        tolerance: 0.01,
        compute: |_| dispersion::valuation::medians().1,
    },
    Figure {
        key: "dispersion/valuation-median-resident-ty2022",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Median assessed valuation per resident pupil on Table SD-1 alone, \
                TY2022, over the 610 districts it publishes a count for",
        pinned: 197_325.70,
        tolerance: 0.01,
        compute: |_| dispersion::valuation::resident_median(2022).map_or(0.0, |(_, median)| median),
    },
    Figure {
        key: "dispersion/valuation-median-resident-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "And TY2024, the latest year the abstract carries, over 609",
        pinned: 251_660.51,
        tolerance: 0.01,
        compute: |_| dispersion::valuation::resident_median(2024).map_or(0.0, |(_, median)| median),
    },
    Figure {
        key: "dispersion/youngstown-denominator-ratio",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Resident pupils per pupil taught, Youngstown City \u{2014} the widest in the state",
        pinned: 2.2337,
        tolerance: 0.0005,
        compute: |_| named_ratio("045161"),
    },
    Figure {
        key: "dispersion/columbus-denominator-ratio",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Resident pupils per pupil taught, Columbus City \u{2014} the largest district \
                with the divergence",
        pinned: 1.6725,
        tolerance: 0.0005,
        compute: |_| named_ratio("043802"),
    },
    Figure {
        key: "dispersion/youngstown-valuation-per-pupil-enrolled",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Youngstown City's assessed valuation per pupil on the Department of Education's \
                count",
        pinned: 172_999.40,
        tolerance: 0.01,
        compute: |_| {
            dispersion::valuation::district("045161")
                .expect("Youngstown joins both tables")
                .on_enrolled()
                .value
        },
    },
    Figure {
        key: "dispersion/youngstown-valuation-per-pupil-resident",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "And on the Department of Taxation's, which is the same property",
        pinned: 77_450.72,
        tolerance: 0.01,
        compute: |_| {
            dispersion::valuation::district("045161")
                .expect("Youngstown joins both tables")
                .on_resident()
                .value
        },
    },
    // Ohio's school construction program, which the corpus had no series for because it looked for
    // one on the paying side. `Ratio` for the correlations; magnitudes with the direction in the
    // key, as everywhere here.
    Figure {
        key: "dispersion/facilities-state-money",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "State capital money reaching Ohio's school districts, FY2009 to FY2024",
        pinned: 12_651_245_000.0,
        tolerance: 1000.0,
        compute: |i| i.facilities.districts.iter().map(|d| d.received).sum(),
    },
    Figure {
        key: "dispersion/facilities-capital-outlay",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "What those districts spent on capital over the same span, from every source",
        pinned: 33_283_507_000.0,
        tolerance: 1000.0,
        compute: |i| i.facilities.districts.iter().map(|d| d.spent).sum(),
    },
    Figure {
        key: "dispersion/facilities-state-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "So the state's share of what Ohio's districts spent on buildings",
        pinned: 0.3801,
        tolerance: 0.0005,
        compute: |i| {
            let received: f64 = i.facilities.districts.iter().map(|d| d.received).sum();
            let spent: f64 = i.facilities.districts.iter().map(|d| d.spent).sum();
            received / spent
        },
    },
    Figure {
        key: "dispersion/facilities-share-poorest-quintile",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The state's share for the fifth of districts with the least assessed value per \
                pupil",
        pinned: 0.5756,
        tolerance: 0.0005,
        compute: |i| i.facilities.by_wealth[0],
    },
    Figure {
        key: "dispersion/facilities-share-wealthiest-quintile",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "And for the fifth with the most, which is the program's own rule measured rather \
                than described",
        pinned: 0.1895,
        tolerance: 0.0005,
        compute: |i| i.facilities.by_wealth[4],
    },
    Figure {
        key: "dispersion/facilities-share-against-wealth-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "A district's fifteen-year state share against the log of its assessed value per \
                pupil \u{2014} negative",
        pinned: 0.4405,
        tolerance: 0.0005,
        compute: |_| dispersion::facilities::share_against_wealth().abs(),
    },
    Figure {
        key: "dispersion/facilities-smallest-district-total",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "What the least-funded of the 606 districts received across the whole span \u{2014} \
                the program is a queue ordered by poverty and it still reached every district",
        pinned: 730_000.0,
        tolerance: 1000.0,
        compute: |i| {
            i.facilities
                .districts
                .iter()
                .map(|d| d.received)
                .fold(f64::INFINITY, f64::min)
        },
    },
    Figure {
        key: "dispersion/facilities-fy2009",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "State capital money in FY2009, which is the largest year the panel holds",
        pinned: 1_356_609_000.0,
        tolerance: 1000.0,
        compute: |i| i.facilities.by_year[&2009].0,
    },
    Figure {
        key: "dispersion/facilities-fy2013",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "And in FY2013, four years later",
        pinned: 492_539_000.0,
        tolerance: 1000.0,
        compute: |i| i.facilities.by_year[&2013].0,
    },
    Figure {
        key: "dispersion/facilities-nonspecified-against-capital-lowest",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The weakest of fifteen yearly correlations between nonspecified state revenue and \
                capital outlay per pupil",
        pinned: 0.4733,
        tolerance: 0.0005,
        compute: |i| {
            i.facilities
                .against_capital
                .iter()
                .map(|(_, r)| *r)
                .fold(f64::INFINITY, f64::min)
        },
    },
    Figure {
        key: "dispersion/facilities-formula-against-capital-highest",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "And the strongest the same correlation reaches for general formula assistance, \
                which is the control the identification rests on",
        pinned: 0.1122,
        tolerance: 0.0005,
        compute: |i| {
            i.facilities
                .formula_against_capital
                .iter()
                .map(|(_, r)| *r)
                .fold(f64::NEG_INFINITY, f64::max)
        },
    },
    Figure {
        key: "dispersion/facilities-peaks-that-are-build-years",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Districts whose largest year of state capital money is a year their own capital \
                spending beat their own median",
        pinned: 0.818,
        tolerance: 0.0005,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| i.facilities.peaks.0 as f64 / i.facilities.peaks.1 as f64,
    },
    // The break the same column has at FY2016, which is what put every figure above on a basis
    // rather than on the column as published. `Ratio` for the correlations, so the prose bound to
    // them carries no per-cent sign; magnitudes with the direction in the key, as everywhere here.
    Figure {
        key: "dispersion/state-column-break-year",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "The fiscal year the survey begins netting Ohio's community-school deduct out of \
                district state revenue, located from the data alone",
        pinned: 2016.0,
        tolerance: 0.0,
        compute: |_| f64::from(dispersion::survey_basis::break_year().expect("one break")),
    },
    Figure {
        key: "dispersion/fy2016-deduct-against-move-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "A district's community-school deduct against its FY2015-to-FY2016 change in \
                state revenue per pupil, on the column as published \u{2014} negative",
        pinned: 0.2506,
        tolerance: 0.0005,
        compute: |i| {
            i.basis
                .transitions
                .iter()
                .find(|t| t.to == 2016)
                .expect("the break")
                .as_published
                .abs()
        },
    },
    Figure {
        key: "dispersion/fy2016-deduct-against-move-corrected-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same correlation with both years on one basis \u{2014} negative, and what is \
                left of it",
        pinned: 0.0183,
        tolerance: 0.0005,
        compute: |i| {
            i.basis
                .transitions
                .iter()
                .find(|t| t.to == 2016)
                .expect("the break")
                .corrected
                .abs()
        },
    },
    Figure {
        key: "dispersion/deduct-against-move-loudest-other-year",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "And the largest the same correlation reaches in any of the other ten transitions \
                the panel holds",
        pinned: 0.1026,
        tolerance: 0.0005,
        compute: |i| {
            i.basis
                .transitions
                .iter()
                .filter(|t| t.to != 2016)
                .map(|t| t.as_published.abs())
                .fold(0.0_f64, f64::max)
        },
    },
    Figure {
        key: "dispersion/fy2016-step-districts-corrected",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts falling more than a fifth across FY2016 once both eras are on one \
                basis, against the twenty-seven the published column shows",
        pinned: 19.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| i.basis.corrected_fallers.0 as f64,
    },
    Figure {
        key: "dispersion/fy2016-step-pupil-share-corrected",
        owner: "crates/dispersion",
        // A `Ratio` and not a `Share`: 0.0166 is under this manifest's share floor, so the prose
        // bound to it carries the bare numeral and no per-cent sign.
        unit: Unit::Ratio,
        label: "And the share of the panel's pupils they hold \u{2014} a quarter of the published \
                figure",
        pinned: 0.0166,
        tolerance: 0.0005,
        compute: |i| i.basis.corrected_fallers.1,
    },
    Figure {
        key: "dispersion/fy2016-step-median-corrected",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The median district's FY2016 step on one basis",
        pinned: 0.1374,
        tolerance: 0.0005,
        compute: |i| i.basis.corrected_step[i.basis.corrected_step.len() / 2].1,
    },
    Figure {
        key: "dispersion/columbus-fy2016-step-corrected",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Columbus City's FY2016 step on one basis, against the 29.22% fall the published \
                column shows",
        pinned: 0.1493,
        tolerance: 0.0005,
        compute: |i| step_of(i, "043802"),
    },
    Figure {
        key: "dispersion/toledo-fy2016-step-corrected",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Toledo City's, against a published 20.49% fall",
        pinned: 0.1388,
        tolerance: 0.0005,
        compute: |i| step_of(i, "044909"),
    },
    Figure {
        key: "dispersion/dayton-fy2016-step-corrected",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "And Dayton City's, the largest gain among Ohio's fourteen largest districts",
        pinned: 0.3214,
        tolerance: 0.0005,
        compute: |i| step_of(i, "043844"),
    },
    Figure {
        key: "dispersion/fy2016-district-state-revenue-fall-negative",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "What Ohio's districts' state revenue fell across FY2016 on the published column \
                \u{2014} negative, as a magnitude",
        pinned: 849_921_000.0,
        tolerance: 1000.0,
        compute: |i| i.basis.fall_and_deduct.0.abs(),
    },
    Figure {
        key: "dispersion/fy2016-community-school-deduct",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "And what those districts paid community schools that year, which the survey \
                stopped crediting them with",
        pinned: 919_992_000.0,
        tolerance: 1000.0,
        compute: |i| i.basis.fall_and_deduct.1,
    },
    Figure {
        key: "dispersion/toledo-deduct-share-fy2015",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Toledo City's community-school deduct as a share of the state revenue the survey \
                credited it with in FY2015",
        pinned: 0.3529,
        tolerance: 0.0005,
        compute: |_| dispersion::survey_basis::deduct_share("044909", 2015).expect("FY2015"),
    },
    Figure {
        key: "dispersion/ohio-local-share-fy2015-published",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Ohio districts' local revenue share in FY2015 on the column as published",
        pinned: 0.5019,
        tolerance: 0.0005,
        compute: |i| i.basis.shares.0[&2015].0,
    },
    Figure {
        key: "dispersion/ohio-local-share-fy2015-corrected",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "And on the same basis FY2016 is already on, which removes five sixths of the \
                jump between them",
        pinned: 0.5239,
        tolerance: 0.0005,
        compute: |i| i.basis.shares.1[&2015].0,
    },
    // ECOT and Cleveland, on the series their nodes said were unpopulated.
    Figure {
        key: "dispersion/ecot-peak-enrolment",
        owner: "crates/dispersion",
        // A `Count` rather than `Pupils`: `V33` is fall membership, a headcount of children on a
        // day, not an average daily membership. The survey publishes it whole and it compares
        // exactly.
        unit: Unit::Count,
        label: "Electronic Classroom of Tomorrow peak enrollment, FY2016, on the Census count",
        pinned: 14_153.0,
        tolerance: 0.0,
        compute: |i| {
            i.closed
                .ecot
                .iter()
                .map(|y| y.enrolment)
                .fold(0.0, f64::max)
        },
    },
    Figure {
        key: "dispersion/ecot-peak-state-revenue",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "And the state money it received that year",
        pinned: 109_371_000.0,
        tolerance: 1000.0,
        compute: |i| {
            i.closed
                .ecot
                .iter()
                .map(|y| y.state * y.enrolment)
                .fold(0.0, f64::max)
        },
    },
    Figure {
        key: "dispersion/ecot-state-revenue-total",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "State money ECOT received across the eight years the survey holds it, FY2009 to \
                FY2017",
        pinned: 666_576_000.0,
        tolerance: 1000.0,
        compute: |i| i.closed.ecot.iter().map(|y| y.state * y.enrolment).sum(),
    },
    Figure {
        key: "dispersion/ecot-funding-against-the-average-district",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "ECOT's state revenue per pupil over the average Ohio district's, FY2016",
        pinned: 1.3995,
        tolerance: 0.0005,
        compute: |i| {
            let year = i
                .closed
                .ecot
                .iter()
                .find(|y| y.fiscal_year == 2016)
                .expect("the panel holds ECOT in FY2016");
            let (total, enrolment) = i.closed.districts[&2016];
            year.state / (total / enrolment)
        },
    },
    Figure {
        key: "dispersion/ecot-share-of-district-state-revenue",
        owner: "crates/dispersion",
        // A `Ratio` and not a `Share`, because 0.0124 is under the floor a share is allowed: at
        // that size the manifest cannot tell a fraction from a percentage typed by mistake. Prose
        // bound to this may not carry a per-cent sign.
        unit: Unit::Ratio,
        label: "ECOT's draw as a fraction of what Ohio's districts received in state money, FY2016",
        pinned: 0.0124,
        tolerance: 0.0005,
        compute: |i| {
            let year = i
                .closed
                .ecot
                .iter()
                .find(|y| y.fiscal_year == 2016)
                .expect("the panel holds ECOT in FY2016");
            year.state * year.enrolment / i.closed.districts[&2016].0
        },
    },
    Figure {
        key: "dispersion/deduct-total",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "State money Ohio's districts were credited with and paid straight to community \
                schools, across the eleven years the survey reports it",
        pinned: 9_285_168_000.0,
        tolerance: 1000.0,
        compute: |_| {
            dispersion::deduct::cumulative()
                .iter()
                .map(|bearer| bearer.paid)
                .sum()
        },
    },
    Figure {
        key: "dispersion/deduct-top-ten-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Share of the whole community-school deduct borne by the ten districts that bore \
                most of it, FY2010 to FY2021",
        pinned: 0.62799,
        tolerance: 0.0005,
        compute: |_| {
            let cumulative = dispersion::deduct::cumulative();
            dispersion::deduct::concentration(&cumulative, 10).expect("districts paid")
        },
    },
    Figure {
        key: "dispersion/deduct-columbus-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Share of the state money Columbus City was credited with that it paid on to \
                community schools, FY2010 to FY2021",
        pinned: 0.35289,
        tolerance: 0.0005,
        compute: |_| {
            dispersion::deduct::cumulative()
                .iter()
                .find(|bearer| bearer.irn == "043802")
                .expect("Columbus is in the panel")
                .share()
                .expect("credited with state money")
        },
    },
    Figure {
        key: "dispersion/deduct-peak-share-of-state-aid",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The community-school deduct at its peak, as a share of the state aid Ohio's \
                districts were credited with, FY2015",
        pinned: 0.09783,
        tolerance: 0.0005,
        compute: |_| {
            dispersion::deduct::by_year()[&2015]
                .share_of_gross()
                .expect("districts are credited with something")
        },
    },
    Figure {
        key: "dispersion/deduct-ecot-share-of-pool",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "ECOT's draw as a share of every dollar Ohio's districts paid community schools, \
                across the years the two overlap",
        pinned: 0.10592,
        tolerance: 0.0005,
        compute: |_| dispersion::deduct::pool_share_across_window("133413").expect("ECOT is held"),
    },
    Figure {
        key: "dispersion/community-schools-never-opened",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Ohio community schools the federal directory lists as scheduled to open and never \
                records as open",
        pinned: 267.0,
        tolerance: 0.0,
        compute: |_| {
            let never = dispersion::community_schools::never_opened().len();
            f64::from(u32::try_from(never).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/community-schools-operating-peak",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Ohio community schools open at the sector\u{2019}s largest, in the 2013-14 \
                directory edition",
        pinned: 391.0,
        tolerance: 0.0,
        compute: |_| {
            let peak = dispersion::community_schools::sector_by_year()
                .values()
                .map(|year| year.open)
                .max()
                .unwrap_or_default();
            f64::from(u32::try_from(peak).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/community-school-ten-year-survival",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Share of Ohio community schools that opened and were still open ten years later, \
                over those the directory could observe that long",
        pinned: 0.60554,
        tolerance: 0.0005,
        compute: |_| {
            dispersion::community_schools::survival(10)
                .rate()
                .expect("schools are at risk")
        },
    },
    // The community school equity supplement, from the department's FY2027 simulator. These are
    // the only figures in the manifest computed over a population that is not the 609-district
    // panel — no school district receives this line, which is why it is reported here rather than
    // priced as a `project::policy` lever.
    Figure {
        key: "dispersion/community-school-equity-supplement-total",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Community school equity supplement paid in the department\u{2019}s FY2027 model",
        pinned: 34_650_906.27,
        tolerance: 1.0,
        compute: |i| i.community_school_equity.enacted,
    },
    Figure {
        key: "dispersion/community-school-equity-supplement-recipients",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Site-based community schools paid the equity supplement in FY2027, of 355 \
                community and STEM schools the department models",
        pinned: 324.0,
        tolerance: 0.0,
        compute: |i| {
            let paid = i
                .community_school_segments
                .iter()
                .filter(|segment| segment.equity_supplement > 0.0)
                .map(|segment| segment.schools)
                .sum::<usize>();
            f64::from(u32::try_from(paid).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/community-school-equity-supplement-stem-schools",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "STEM schools paid no equity supplement in FY2027, against a redbook that has the \
                introduced budget extending it to them",
        pinned: 8.0,
        tolerance: 0.0,
        compute: |i| {
            let stem = i
                .community_school_segments
                .iter()
                .filter(|segment| {
                    segment.designation
                        == dispersion::community_school_funding::Designation::Stem
                })
                .map(|segment| segment.schools)
                .sum::<usize>();
            f64::from(u32::try_from(stem).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/community-school-equity-supplement-at-the-former-rate",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "What the same 324 recipients would be paid at the $650 H.B. 33 set, which H.B. 96 \
                cut to $400",
        pinned: 56_307_722.68,
        tolerance: 1.0,
        compute: |i| i.community_school_equity.at_the_former_rate,
    },
    Figure {
        key: "dispersion/community-school-equity-supplement-rate-cut",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "What the cut from $650 to $400 takes out of the equity supplement, over an \
                unchanged population",
        pinned: 21_656_816.41,
        tolerance: 1.0,
        compute: |i| i.community_school_equity.at_the_former_rate - i.community_school_equity.enacted,
    },
    Figure {
        key: "dispersion/community-school-equity-supplement-extending-to-stem",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "What extending the equity supplement to the eight STEM schools would add at the \
                enacted FY2027 rate \u{2014} the change the act did not make",
        pinned: 1_834_208.52,
        tolerance: 1.0,
        compute: |i| i.community_school_equity.extending_to_stem,
    },
    Figure {
        key: "dispersion/community-school-equity-share-of-state-support",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The equity supplement as a share of total state support to community and STEM \
                schools, FY2027",
        pinned: 0.02292,
        tolerance: 0.0005,
        compute: |i| i.community_school_equity.enacted / i.community_school_state_support,
    },
    // The other year of the rate schedule with a model behind it. FY2025 is here to verify a
    // parameter, not to be differenced against FY2027 — see `Vintage` for why differencing the
    // two measures four changes at once.
    Figure {
        key: "dispersion/community-school-equity-supplement-fy2025-total",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Community school equity supplement paid in the department\u{2019}s archived FY2025 \
                model, at the $650 H.B. 33 set",
        pinned: 54_846_889.80,
        tolerance: 1.0,
        compute: |i| i.community_school_equity_fy2025.enacted,
    },
    Figure {
        key: "dispersion/community-school-equity-supplement-fy2025-recipients",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Site-based community schools paid the equity supplement in FY2025, of 343 \
                community and STEM schools the department modeled that year",
        pinned: 317.0,
        tolerance: 0.0,
        compute: |i| {
            let paid = i
                .community_school_segments_fy2025
                .iter()
                .filter(|segment| segment.equity_supplement > 0.0)
                .map(|segment| segment.schools)
                .sum::<usize>();
            f64::from(u32::try_from(paid).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/community-school-equity-supplement-verified-rate-years",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Years of the equity supplement\u{2019}s three-year rate schedule verified against \
                a department funding model, the third resting on the act alone and permanently so",
        pinned: 2.0,
        tolerance: 0.0,
        compute: |_| {
            let verified = dispersion::community_school_funding::EQUITY_RATES
                .iter()
                .filter(|rate| rate.verified_against_a_model)
                .count();
            f64::from(u32::try_from(verified).unwrap_or(u32::MAX))
        },
    },
    // The joint vocational districts, from six years of the department's payment reports. The
    // second population in this manifest outside the 609-district panel, and the only one the
    // corpus can watch across an amendment to its own method — see
    // `corpus/formula-component/fsfp-jvsd-state-share-of-base-cost`.
    Figure {
        key: "dispersion/jvsd-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Joint vocational school districts the department funds, agreed by its payment \
                reports and by the federal directory",
        pinned: 49.0,
        tolerance: 0.0,
        compute: |i| {
            let latest = i
                .jvsd
                .iter()
                .filter(|d| d.fiscal_year == dispersion::jvsd_funding::LAST_YEAR)
                .count();
            f64::from(u32::try_from(latest).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/jvsd-item-7-delta-fy2026",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "What H.B. 96 item 7 adds to JVSD base cost aid in FY2026, against prior law\u{2019}s \
                arithmetic over the same districts and year",
        pinned: 10_249_746.61,
        tolerance: 1.0,
        compute: |i| i.jvsd_item_7.map_or(f64::NAN, |incidence| incidence.delta()),
    },
    Figure {
        key: "dispersion/jvsd-item-7-better-off-fy2026",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Joint vocational districts better off under item 7 in FY2026 \u{2014} the ones \
                enrolling above their three-year average",
        pinned: 36.0,
        tolerance: 0.0,
        compute: |i| {
            i.jvsd_item_7.map_or(f64::NAN, |incidence| {
                f64::from(u32::try_from(incidence.better_off).unwrap_or(u32::MAX))
            })
        },
    },
    Figure {
        key: "dispersion/jvsd-carried-forward-enrolment-fy2027",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Joint vocational districts whose FY2027 enrolled ADM is FY2026\u{2019}s exactly, \
                which under item 7 is the count the state share multiplies",
        pinned: 43.0,
        tolerance: 0.0,
        compute: |i| {
            let prior: std::collections::BTreeMap<String, f64> = i
                .jvsd
                .iter()
                .filter(|d| d.fiscal_year == dispersion::jvsd_funding::FIRST_ITEM_7_YEAR)
                .map(|d| (d.irn.clone(), d.enrolled_adm))
                .collect();
            let repeated = i
                .jvsd
                .iter()
                .filter(|d| d.fiscal_year == dispersion::jvsd_funding::LAST_YEAR)
                .filter(|d| {
                    prior
                        .get(&d.irn)
                        .is_some_and(|was| (was - d.enrolled_adm).abs() < f64::EPSILON)
                })
                .count();
            f64::from(u32::try_from(repeated).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/jvsd-lowest-state-share-fy2027",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The lowest JVSD state share of base cost in FY2027, against a 10% minimum no \
                district has reached in six years",
        pinned: 0.10923,
        tolerance: 0.0001,
        compute: |i| {
            i.jvsd
                .iter()
                .filter(|d| d.fiscal_year == dispersion::jvsd_funding::LAST_YEAR)
                .map(|d| d.state_share_percentage)
                .fold(f64::INFINITY, f64::min)
        },
    },
    Figure {
        key: "dispersion/jvsd-total-state-support-fy2026",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Total state support to the 49 joint vocational districts in FY2026, as the \
                department paid it rather than as the greenbook scored it",
        pinned: 559_089_218.26,
        tolerance: 1.0,
        compute: |i| jvsd_total_state_support(i, dispersion::jvsd_funding::FIRST_ITEM_7_YEAR),
    },
    Figure {
        key: "dispersion/jvsd-total-state-support-fy2027",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Total state support to the 49 joint vocational districts in FY2027, from the \
                September payment report",
        pinned: 591_155_954.03,
        tolerance: 1.0,
        compute: |i| jvsd_total_state_support(i, dispersion::jvsd_funding::LAST_YEAR),
    },
    // The career-technical planning districts. Counts and a share of career-technical enrolment;
    // no dollars, because the statute pays on enrolled ADM and this source publishes a different
    // measure — see `corpus/parameter/career-technical-category-multiples`.
    Figure {
        key: "dispersion/ctpd-members-outside-the-panel",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Career-technical planning district members that are not districts \u{2014} \
                community and STEM schools, FY2025",
        pinned: 347.0,
        tolerance: 0.0,
        compute: |i| f64::from(u32::try_from(i.ctpd.other).unwrap_or(u32::MAX)),
    },
    Figure {
        key: "dispersion/ctpd-share-of-members-outside-the-panel",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Share of planning district members that the 609-district panel cannot carry, \
                FY2025",
        pinned: 0.36373,
        tolerance: 0.0005,
        compute: |i| i.ctpd.share_of_members(),
    },
    Figure {
        key: "dispersion/ctpd-share-of-career-technical-enrolment-outside-the-panel",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The same population as a share of career-technical enrollment rather than of \
                members \u{2014} not of enrolled ADM, which the statute pays on and this source \
                does not publish",
        pinned: 0.04749,
        tolerance: 0.0005,
        compute: |i| i.ctpd.share_of_career_technical_enrolment(),
    },
    Figure {
        key: "dispersion/ctpd-members-outside-the-panel-with-no-enrolment",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Non-district planning district members carrying no career-technical enrollment at \
                all, FY2025",
        pinned: 277.0,
        tolerance: 0.0,
        compute: |i| {
            f64::from(u32::try_from(i.ctpd.other_with_no_enrolment).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/ecot-directory-editions",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Consecutive federal directory editions naming ECOT, 2000-01 through 2018-19",
        pinned: 19.0,
        tolerance: 0.0,
        compute: |_| {
            let editions = dispersion::lea_directory::panel()
                .iter()
                .filter(|agency| agency.irn == "133413")
                .count();
            f64::from(u32::try_from(editions).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "project/expansion-shortfall-no-mix-explains",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How far the average EdChoice Expansion award falls below the lowest figure any \
                grade mix could produce, 2024-25",
        pinned: 541.59,
        tolerance: 0.01,
        compute: |_| {
            let programmes = project::scholarship::report::programmes();
            let average = programmes["edchoice-expansion"]
                .published_average
                .expect("the report publishes it");
            project::scholarship::shortfall_no_mix_explains(average).expect("below the ceiling")
        },
    },
    Figure {
        key: "project/expansion-shortfall-aggregate",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "That shortfall across every EdChoice Expansion recipient, 2024-25",
        pinned: 54_667_553.01,
        tolerance: 1.0,
        compute: |_| {
            let programmes = project::scholarship::report::programmes();
            let expansion = &programmes["edchoice-expansion"];
            let average = expansion.published_average.expect("the report publishes it");
            project::scholarship::shortfall_no_mix_explains(average).expect("below the ceiling")
                * expansion.students
        },
    },
    Figure {
        key: "project/traditional-greatest-k8-share",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The largest share of Traditional EdChoice recipients that can be in grades \
                kindergarten through eight, given the average award the report publishes",
        pinned: 0.345_625,
        tolerance: 0.0005,
        compute: |_| {
            let programmes = project::scholarship::report::programmes();
            let average = programmes["traditional-edchoice"]
                .published_average
                .expect("the report publishes it");
            project::scholarship::greatest_k8_share(average).expect("inside the schedule")
        },
    },
    Figure {
        key: "project/expansion-decay-explaining-the-gap",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The mean decay factor the income formula would have to apply if it explained the \
                whole gap between the two EdChoice averages",
        pinned: 0.72824,
        tolerance: 0.0005,
        compute: |_| {
            let programmes = project::scholarship::report::programmes();
            let average = |key: &str| {
                programmes[key]
                    .published_average
                    .expect("the report publishes it")
            };
            project::scholarship::decay_explaining_the_whole_gap(
                average("edchoice-expansion"),
                average("traditional-edchoice"),
            )
            .expect("both are positive")
        },
    },
    Figure {
        key: "project/expansion-income-explaining-the-gap",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The multiple of the federal poverty guidelines at which the statute pays that \
                factor \u{2014} a floor on the mean under that reading",
        pinned: 4.95751,
        tolerance: 0.005,
        compute: |_| {
            let programmes = project::scholarship::report::programmes();
            let average = |key: &str| {
                programmes[key]
                    .published_average
                    .expect("the report publishes it")
            };
            let factor = project::scholarship::decay_explaining_the_whole_gap(
                average("edchoice-expansion"),
                average("traditional-edchoice"),
            )
            .expect("both are positive");
            project::scholarship::income_paying(factor).expect("inside the curve")
        },
    },
    Figure {
        key: "project/expansion-estimated-payments-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "LSC\u{2019}s estimate of EdChoice Expansion scholarship payments, FY2027",
        pinned: 563_500_000.0,
        tolerance: 1.0,
        compute: |_| table_five("edchoice-expansion", 2027),
    },
    Figure {
        key: "project/scholarship-channel-estimated-payments-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "LSC\u{2019}s estimate of all five scholarship programs\u{2019} payments, FY2027",
        pinned: 1_251_100_000.0,
        tolerance: 1.0,
        compute: |_| table_five("channel", 2027),
    },
    Figure {
        key: "project/scholarship-channel-enacted-payments-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "LSC\u{2019}s estimate of all five scholarship programs\u{2019} payments, FY2027, \
                remade for the enacted act",
        pinned: 1_264_900_000.0,
        tolerance: 1.0,
        compute: |_| {
            table_three(
                "channel",
                project::scholarship::bounds::Measure::Payments,
                2027,
            )
        },
    },
    Figure {
        key: "project/expansion-enacted-students-fy2027",
        owner: "crates/project",
        unit: Unit::Count,
        label: "LSC\u{2019}s estimate of EdChoice expansion participation, FY2027",
        pinned: 113_962.0,
        tolerance: 0.0,
        compute: |_| {
            table_three(
                "edchoice-expansion",
                project::scholarship::bounds::Measure::Participation,
                2027,
            )
        },
    },
    // The one FY2026 figure after H.B. 96 that is not the act's own estimate: LSC's in-year count
    // and cost of traditional EdChoice, against the enacted greenbook's Table 3. Bound as levels
    // and as gaps, since a gap is what the prose argues from and a level binding does not hold it.
    Figure {
        key: "project/traditional-enacted-students-fy2026",
        owner: "crates/project",
        unit: Unit::Count,
        label: "LSC\u{2019}s estimate of traditional EdChoice participation, FY2026, for the \
                enacted act",
        pinned: 45_260.0,
        tolerance: 0.0,
        compute: |_| {
            table_three(
                "traditional-edchoice",
                project::scholarship::bounds::Measure::Participation,
                2026,
            )
        },
    },
    Figure {
        key: "project/traditional-enacted-payments-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "LSC\u{2019}s estimate of traditional EdChoice payments, FY2026, for the enacted act",
        pinned: 316_500_000.0,
        tolerance: 1.0,
        compute: |_| {
            table_three(
                "traditional-edchoice",
                project::scholarship::bounds::Measure::Payments,
                2026,
            )
        },
    },
    Figure {
        key: "project/traditional-footnotes-students-fy2026",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Traditional EdChoice recipients as of December 2025, per LSC\u{2019}s January \
                2026 Budget Footnotes",
        pinned: 42_000.0,
        tolerance: 0.0,
        compute: |_| {
            footnotes_traditional_fy2026(project::scholarship::bounds::Measure::Participation)
        },
    },
    Figure {
        key: "project/traditional-footnotes-payments-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "LSC\u{2019}s in-year estimate of traditional EdChoice payments, FY2026, per its \
                January 2026 Budget Footnotes",
        pinned: 280_000_000.0,
        tolerance: 1.0,
        compute: |_| footnotes_traditional_fy2026(project::scholarship::bounds::Measure::Payments),
    },
    Figure {
        key: "project/traditional-footnotes-students-below-enacted-fy2026",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How far LSC\u{2019}s in-year count of traditional EdChoice recipients sits below \
                the enacted estimate, FY2026",
        pinned: 3_260.0,
        tolerance: 0.0,
        compute: |_| {
            use project::scholarship::bounds::Measure;
            table_three("traditional-edchoice", Measure::Participation, 2026)
                - footnotes_traditional_fy2026(Measure::Participation)
        },
    },
    Figure {
        key: "project/traditional-footnotes-payments-below-enacted-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How far LSC\u{2019}s in-year estimate of traditional EdChoice payments sits below \
                the enacted estimate, FY2026",
        pinned: 36_500_000.0,
        tolerance: 1.0,
        compute: |_| {
            use project::scholarship::bounds::Measure;
            table_three("traditional-edchoice", Measure::Payments, 2026)
                - footnotes_traditional_fy2026(Measure::Payments)
        },
    },
    // The tangible personal property replacement payments, one actual per fiscal year across the
    // lines that carried them (#784), business and utility summed through FY2015. Bound per year
    // because the node states the schedule year by year, and a level binding is what a sentence
    // about one year argues from.
    Figure {
        key: "project/tpp-replacement-paid-fy2006",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2006",
        pinned: 193_121_397.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2006),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2007",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2007",
        pinned: 520_306_777.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2007),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2008",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2008",
        pinned: 706_305_208.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2008),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2009",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2009",
        pinned: 881_780_537.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2009),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2010",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2010",
        pinned: 1_121_205_247.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2010),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2011",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2011",
        pinned: 1_129_069_307.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2011),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2012",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2012",
        pinned: 759_915_156.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2012),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2013",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2013",
        pinned: 510_103_809.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2013),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2014",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2014",
        pinned: 509_654_246.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2014),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2015",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, business and utility together, FY2015",
        pinned: 509_467_946.0,
        tolerance: 1.0,
        compute: |_| tpp_paid(2015),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2016",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2016",
        pinned: 357_705_800.41,
        tolerance: 1.0,
        compute: |_| tpp_paid(2016),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2017",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2017",
        pinned: 245_472_982.75,
        tolerance: 1.0,
        compute: |_| tpp_paid(2017),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2018",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2018",
        pinned: 204_889_269.03,
        tolerance: 1.0,
        compute: |_| tpp_paid(2018),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2019",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2019",
        pinned: 162_559_213.60,
        tolerance: 1.0,
        compute: |_| tpp_paid(2019),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2020",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2020",
        pinned: 132_343_760.90,
        tolerance: 1.0,
        compute: |_| tpp_paid(2020),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2021",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2021",
        pinned: 107_117_742.48,
        tolerance: 1.0,
        compute: |_| tpp_paid(2021),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2022",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2022",
        pinned: 84_516_160.58,
        tolerance: 1.0,
        compute: |_| tpp_paid(2022),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2023",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2023",
        pinned: 67_964_347.75,
        tolerance: 1.0,
        compute: |_| tpp_paid(2023),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2024",
        pinned: 58_694_690.38,
        tolerance: 1.0,
        compute: |_| tpp_paid(2024),
    },
    Figure {
        key: "project/tpp-replacement-paid-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments made to school districts, FY2025",
        pinned: 51_409_161.60,
        tolerance: 1.0,
        compute: |_| tpp_paid(2025),
    },
    Figure {
        key: "project/tpp-supplement-paid-fy2016",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "School District TPP Supplement paid, FY2016",
        pinned: 39_290_230.0,
        tolerance: 1.0,
        compute: |_| supplement_paid(2016),
    },
    Figure {
        key: "project/tpp-supplement-paid-fy2017",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "School District TPP Supplement paid, FY2017",
        pinned: 44_208_587.0,
        tolerance: 1.0,
        compute: |_| supplement_paid(2017),
    },
    Figure {
        key: "project/tpp-supplement-paid-fy2018",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "School District TPP Supplement paid, FY2018",
        pinned: 9_467_328.0,
        tolerance: 1.0,
        compute: |_| supplement_paid(2018),
    },
    // The supplement's FY2017 appropriation as adjusted, against an enacted $0: H.B. 64's veto
    // struck the $78.3 million, and the H.B. 64 actuals workbook still carries $44 million of
    // authority for the year. Bound because the node says the payment had authority it cannot name.
    Figure {
        key: "project/tpp-supplement-adjusted-fy2017",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "School District TPP Supplement adjusted appropriation, FY2017",
        pinned: 44_000_000.0,
        tolerance: 1.0,
        compute: |_| {
            project::ledger::appropriations::lines()
                .into_iter()
                .find(|l| l.line_item == "200697" && l.fiscal_year == 2017 && l.kind == "adjusted")
                .expect("the H.B. 64 actuals workbook carries an FY2017 adjusted row")
                .amount
        },
    },
    Figure {
        key: "project/tpp-replacement-enacted-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments appropriated by H.B. 96, FY2026",
        pinned: 46_478_241.0,
        tolerance: 1.0,
        compute: |_| enacted_line("200417", 2026),
    },
    Figure {
        key: "project/tpp-replacement-enacted-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Tangible personal property replacement payments appropriated by H.B. 96, FY2027",
        pinned: 42_618_185.0,
        tolerance: 1.0,
        compute: |_| enacted_line("200417", 2027),
    },
    Figure {
        key: "project/tpp-replacement-fy2025-share-of-fy2011",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Replacement payments made in FY2025 as a share of the FY2011 peak",
        pinned: 0.0455,
        tolerance: 0.0005,
        compute: |_| tpp_paid(2025) / tpp_paid(2011),
    },
    Figure {
        key: "dispersion/community-school-comprehensive-tilt",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Community schools\u{2019} share of the comprehensive support list against their \
                share of Ohio\u{2019}s report-card buildings",
        pinned: 4.86510,
        tolerance: 0.005,
        compute: |_| {
            dispersion::identified::tilt("csi", dispersion::identified::Sector::Community)
                .expect("the list is not empty")
        },
    },
    Figure {
        key: "dispersion/community-school-additional-tilt",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same against the additional targeted support list, where the sector is \
                under-represented rather than over",
        pinned: 0.45740,
        tolerance: 0.005,
        compute: |_| {
            dispersion::identified::tilt("atsi", dispersion::identified::Sector::Community)
                .expect("the list is not empty")
        },
    },
    Figure {
        key: "dispersion/dropout-recovery-community-operated",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Dropout recovery identifications operated by a community school, of 76 in Ohio",
        pinned: 73.0,
        tolerance: 0.0,
        compute: |_| {
            let schools = dispersion::community_schools::schools();
            let operated = dispersion::identified::identifications()
                .into_iter()
                .filter(|one| one.school_type == dispersion::identified::DROPOUT_RECOVERY)
                .filter(|one| {
                    dispersion::building::by_irn(&one.building_irn).is_some_and(|building| {
                        schools.iter().any(|s| s.irn == building.district_irn)
                    })
                })
                .count();
            f64::from(u32::try_from(operated).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "dispersion/community-school-comprehensive-rate-floor",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Community school buildings on the comprehensive support list once dropout \
                recovery is taken off both sides \u{2014} a floor",
        pinned: 0.13924,
        tolerance: 0.0005,
        compute: |_| {
            dispersion::identified::comprehensive_without_dropout_recovery(
                dispersion::identified::Sector::Community,
            )
            .rate()
            .expect("the sector has buildings")
        },
    },
    Figure {
        key: "dispersion/subgroup-tier-disability-only",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Subgroup-tier buildings put there by the disability subgroup alone, of 177, none \
                of them a community school",
        pinned: 86.0,
        tolerance: 0.0,
        compute: |_| {
            let only = dispersion::identified::identifications()
                .into_iter()
                .filter(|one| one.status == "tsi" || one.status == "atsi")
                .filter(|one| {
                    one.subgroups.as_slice()
                        == [dispersion::identified::DISABILITY_SUBGROUP.to_string()]
                })
                .count();
            f64::from(u32::try_from(only).unwrap_or(u32::MAX))
        },
    },
    Figure {
        key: "project/transportation-floor-value",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the transportation minimum state share pays above what districts\u{2019} own \
                shares would, FY2027",
        pinned: 289_611_593.21,
        tolerance: 1.0,
        compute: |_| project::transport::floor::value_of_the_floor(2027).expect("FY2027"),
    },
    Figure {
        key: "project/transportation-floor-poorest-quintile",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The transportation floor per pupil in the least wealthy fifth of districts by \
                assessed valuation, FY2027",
        pinned: 3.18,
        tolerance: 0.05,
        compute: |_| {
            project::transport::floor::incidence(2027).expect("FY2027")[0]
                .per_pupil()
                .expect("the band has pupils")
        },
    },
    Figure {
        key: "project/transportation-floor-richest-quintile",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same in the wealthiest fifth, FY2027",
        pinned: 405.92,
        tolerance: 0.5,
        compute: |_| {
            project::transport::floor::incidence(2027).expect("FY2027")[4]
                .per_pupil()
                .expect("the band has pupils")
        },
    },
    Figure {
        key: "dispersion/cleveland-state-revenue-real-change-negative",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Cleveland Municipal state revenue per pupil, FY2010 to FY2024, net of the \
                community-school deduct in both years, in constant dollars \u{2014} negative",
        pinned: 0.12912,
        tolerance: 0.0005,
        compute: |i| i.basis.restated["043786"].real.abs(),
    },
    Figure {
        key: "dispersion/cleveland-enrolment-change-negative",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Cleveland Municipal enrollment over the same span \u{2014} negative",
        pinned: 0.3225,
        tolerance: 0.0005,
        compute: |i| i.closed.cleveland_enrolment.nominal.abs(),
    },
    // The pair's fifteen years, and the four measures its two nodes recorded as not held. Real
    // changes are exported as magnitudes with the direction in the key, except Perrysburg's local
    // revenue, which is the one that rises and whose sign is the finding.
    Figure {
        key: "dispersion/toledo-state-revenue-real-change-negative",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Toledo City state revenue per pupil, FY2010 to FY2024, net of the \
                community-school deduct in both years, in constant dollars \u{2014} negative",
        pinned: 0.15062,
        tolerance: 0.0005,
        compute: |i| i.basis.restated["044909"].real.abs(),
    },
    Figure {
        key: "dispersion/perrysburg-state-revenue-real-change-negative",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Perrysburg Exempted Village state revenue per pupil over the same span and on \
                the same basis \u{2014} negative, and deeper than Toledo's",
        pinned: 0.20286,
        tolerance: 0.0005,
        compute: |i| i.basis.restated["045583"].real.abs(),
    },
    Figure {
        key: "dispersion/toledo-local-revenue-real-change-negative",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Toledo City local revenue per pupil over the same span, in constant dollars \
                \u{2014} negative",
        pinned: 0.08141,
        tolerance: 0.0005,
        compute: |i| i.pair.toledo_local.real.abs(),
    },
    Figure {
        key: "dispersion/perrysburg-local-revenue-real-change",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Perrysburg Exempted Village local revenue per pupil over the same span \u{2014} \
                the one series of the four that rises",
        pinned: 0.22336,
        tolerance: 0.0005,
        compute: |i| i.pair.perrysburg_local.real,
    },
    Figure {
        key: "dispersion/toledo-valuation-per-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Toledo City assessed valuation per pupil, TY2023",
        pinned: 135_506.32,
        tolerance: 1.0,
        compute: |i| i.pair.toledo.valuation_per_pupil,
    },
    Figure {
        key: "dispersion/perrysburg-valuation-per-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Perrysburg Exempted Village assessed valuation per pupil, TY2023",
        pinned: 270_202.33,
        tolerance: 1.0,
        compute: |i| i.pair.perrysburg.valuation_per_pupil,
    },
    Figure {
        key: "dispersion/toledo-effective-millage",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Toledo City effective Class I operating millage, TY2023",
        pinned: 35.5476,
        tolerance: 0.0005,
        compute: |i| i.pair.toledo.effective_millage,
    },
    Figure {
        key: "dispersion/perrysburg-effective-millage",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Perrysburg Exempted Village effective Class I operating millage, TY2023 \u{2014} \
                the higher of the two",
        pinned: 39.15,
        tolerance: 0.0005,
        compute: |i| i.pair.perrysburg.effective_millage,
    },
    Figure {
        key: "dispersion/median-class1-effective-millage-ty2021",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median effective Class I operating rate across the 611 districts of \
                Table SD-1, TY2021, in mills",
        pinned: 24.91,
        tolerance: 0.0005,
        compute: |_| dispersion::sd1::rates(2021).map_or(0.0, |rates| rates.class1_median),
    },
    Figure {
        key: "dispersion/median-class2-effective-millage-ty2021",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median effective Class II operating rate, TY2021, in mills",
        pinned: 29.3307,
        tolerance: 0.0005,
        compute: |_| dispersion::sd1::rates(2021).map_or(0.0, |rates| rates.class2_median),
    },
    Figure {
        key: "dispersion/districts-at-twenty-mills-ty2021",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate reads 20.00 mills to the \
                hundredth, TY2021",
        pinned: 102.0,
        tolerance: 0.0,
        compute: |_| dispersion::sd1::rates(2021).map_or(0.0, |rates| rates.at_the_floor as f64),
    },
    Figure {
        key: "dispersion/districts-within-half-a-mill-of-twenty-ty2021",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate is within half a mill of twenty \
                either side, TY2021",
        pinned: 171.0,
        tolerance: 0.0,
        compute: |_| dispersion::sd1::rates(2021).map_or(0.0, |rates| rates.near_the_floor as f64),
    },
    Figure {
        key: "dispersion/median-class1-effective-millage-ty2022",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median effective Class I operating rate across the 611 districts of \
                Table SD-1, TY2022, in mills",
        pinned: 24.5571,
        tolerance: 0.0005,
        compute: |_| dispersion::sd1::rates(2022).map_or(0.0, |rates| rates.class1_median),
    },
    Figure {
        key: "dispersion/median-class2-effective-millage-ty2022",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median effective Class II operating rate, TY2022, in mills",
        pinned: 28.6664,
        tolerance: 0.0005,
        compute: |_| dispersion::sd1::rates(2022).map_or(0.0, |rates| rates.class2_median),
    },
    Figure {
        key: "dispersion/districts-at-twenty-mills-ty2022",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate reads 20.00 mills to the \
                hundredth, TY2022",
        pinned: 137.0,
        tolerance: 0.0,
        compute: |_| dispersion::sd1::rates(2022).map_or(0.0, |rates| rates.at_the_floor as f64),
    },
    Figure {
        key: "dispersion/districts-within-half-a-mill-of-twenty-ty2022",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate is within half a mill of twenty \
                either side, TY2022",
        pinned: 180.0,
        tolerance: 0.0,
        compute: |_| dispersion::sd1::rates(2022).map_or(0.0, |rates| rates.near_the_floor as f64),
    },
    Figure {
        key: "dispersion/median-class1-effective-millage-ty2023",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median effective Class I operating rate across the 611 districts of \
                Table SD-1, TY2023, in mills",
        pinned: 23.31,
        tolerance: 0.0005,
        compute: |_| dispersion::sd1::rates(2023).map_or(0.0, |rates| rates.class1_median),
    },
    Figure {
        key: "dispersion/median-class2-effective-millage-ty2023",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median effective Class II operating rate, TY2023, in mills",
        pinned: 27.46,
        tolerance: 0.0005,
        compute: |_| dispersion::sd1::rates(2023).map_or(0.0, |rates| rates.class2_median),
    },
    Figure {
        key: "dispersion/districts-at-twenty-mills-ty2023",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate reads 20.00 mills to the \
                hundredth, TY2023",
        pinned: 172.0,
        tolerance: 0.0,
        compute: |_| dispersion::sd1::rates(2023).map_or(0.0, |rates| rates.at_the_floor as f64),
    },
    Figure {
        key: "dispersion/districts-within-half-a-mill-of-twenty-ty2023",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate is within half a mill of twenty \
                either side, TY2023",
        pinned: 232.0,
        tolerance: 0.0,
        compute: |_| dispersion::sd1::rates(2023).map_or(0.0, |rates| rates.near_the_floor as f64),
    },
    Figure {
        key: "dispersion/median-class1-effective-millage-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median effective Class I operating rate across the 611 districts of \
                Table SD-1, TY2024, in mills",
        pinned: 22.8029,
        tolerance: 0.0005,
        compute: |_| dispersion::sd1::rates(2024).map_or(0.0, |rates| rates.class1_median),
    },
    Figure {
        key: "dispersion/median-class2-effective-millage-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median effective Class II operating rate, TY2024, in mills",
        pinned: 26.263,
        tolerance: 0.0005,
        compute: |_| dispersion::sd1::rates(2024).map_or(0.0, |rates| rates.class2_median),
    },
    Figure {
        key: "dispersion/districts-within-half-a-mill-of-twenty-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate is within half a mill of twenty \
                either side, TY2024",
        pinned: 240.0,
        tolerance: 0.0,
        compute: |_| dispersion::sd1::rates(2024).map_or(0.0, |rates| rates.near_the_floor as f64),
    },
    // `parameter/tax-reduction-factor`: the class split of the reduction, read against the
    // utility millage, which no reduction factor reaches.
    Figure {
        key: "dispersion/utility-millage-matches-voted-millage-ty2023",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose Table SD-1 public utility millage matches the profile's voted \
                current operating millage, TY2023",
        pinned: 606.0,
        tolerance: 0.0,
        compute: |_| utility_millage_matches_voted() as f64,
    },
    Figure {
        key: "dispersion/median-class1-reduction-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Median share of gross current-expense millage removed from Class I by \
                reduction factors, TY2024",
        pinned: 0.425_592_859,
        tolerance: 0.000_05,
        compute: |_| {
            dispersion::sd1::class_reductions(2024).map_or(f64::NAN, |year| year.class1_median)
        },
    },
    Figure {
        key: "dispersion/median-class2-reduction-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Median share of gross current-expense millage removed from Class II by \
                reduction factors, TY2024",
        pinned: 0.334_634_175,
        tolerance: 0.000_05,
        compute: |_| {
            dispersion::sd1::class_reductions(2024).map_or(f64::NAN, |year| year.class2_median)
        },
    },
    Figure {
        key: "dispersion/districts-at-twenty-class2-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class II rate is exactly twenty mills, TY2024",
        pinned: 74.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::sd1::class_reductions(2024)
                .map_or(f64::NAN, |year| year.class2_at_the_floor as f64)
        },
    },
    Figure {
        key: "dispersion/districts-at-twenty-both-classes-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts at exactly twenty mills in both classes, TY2024",
        pinned: 57.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::sd1::class_reductions(2024)
                .map_or(f64::NAN, |year| year.both_at_the_floor as f64)
        },
    },
    Figure {
        key: "dispersion/class2-rate-above-class1-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class II rate is above their Class I rate, TY2024",
        pinned: 437.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::sd1::class_reductions(2024)
                .map_or(f64::NAN, |year| year.class2_above_class1 as f64)
        },
    },
    Figure {
        key: "dispersion/class-reduction-districts-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts publishing a gross rate and both class rates, TY2024",
        pinned: 611.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::sd1::class_reductions(2024).map_or(f64::NAN, |year| year.districts as f64)
        },
    },
    // Cleveland Heights-University Heights through Cuyahoga County's TY2024 reappraisal.
    Figure {
        key: "dispersion/cleveland-heights-gross-millage-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Cleveland Heights-University Heights gross current-expense millage, TY2024",
        pinned: 149.5,
        tolerance: 0.0005,
        compute: |_| {
            dispersion::sd1::at("043794", 2024)
                .as_ref()
                .and_then(dispersion::sd1::gross_millage)
                .unwrap_or(f64::NAN)
        },
    },
    Figure {
        key: "dispersion/cleveland-heights-class1-value-growth-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Cleveland Heights-University Heights Class I value growth, TY2023 to TY2024",
        pinned: 0.409_293_224,
        tolerance: 0.000_05,
        compute: |_| {
            sd1_class_growth(
                "043794",
                2024,
                dispersion::sd1::Class::One,
                dispersion::sd1::Class::value,
            )
        },
    },
    Figure {
        key: "dispersion/cleveland-heights-class2-value-growth-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Cleveland Heights-University Heights Class II value growth, TY2023 to TY2024",
        pinned: 0.095_274_682,
        tolerance: 0.000_05,
        compute: |_| {
            sd1_class_growth(
                "043794",
                2024,
                dispersion::sd1::Class::Two,
                dispersion::sd1::Class::value,
            )
        },
    },
    Figure {
        key: "dispersion/cleveland-heights-class1-taxes-growth-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Cleveland Heights-University Heights Class I current-expense taxes charged \
                growth, TY2023 to TY2024",
        pinned: 0.027_543_054,
        tolerance: 0.000_05,
        compute: |_| {
            sd1_class_growth(
                "043794",
                2024,
                dispersion::sd1::Class::One,
                dispersion::sd1::Class::taxes_charged,
            )
        },
    },
    Figure {
        key: "dispersion/cleveland-heights-class2-taxes-growth-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Cleveland Heights-University Heights Class II current-expense taxes charged \
                growth, TY2023 to TY2024",
        pinned: 0.021_121_212,
        tolerance: 0.000_05,
        compute: |_| {
            sd1_class_growth(
                "043794",
                2024,
                dispersion::sd1::Class::Two,
                dispersion::sd1::Class::taxes_charged,
            )
        },
    },
    Figure {
        key: "dispersion/cleveland-heights-class1-rate-ty2023",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Cleveland Heights-University Heights effective Class I rate, TY2023, in mills",
        pinned: 70.02,
        tolerance: 0.0005,
        compute: |_| sd1_class_rate("043794", 2023, dispersion::sd1::Class::One),
    },
    Figure {
        key: "dispersion/cleveland-heights-class1-rate-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Cleveland Heights-University Heights effective Class I rate, TY2024, in mills",
        pinned: 51.0509,
        tolerance: 0.0005,
        compute: |_| sd1_class_rate("043794", 2024, dispersion::sd1::Class::One),
    },
    Figure {
        key: "dispersion/cleveland-heights-class2-rate-ty2023",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Cleveland Heights-University Heights effective Class II rate, TY2023, in mills",
        pinned: 90.78,
        tolerance: 0.0005,
        compute: |_| sd1_class_rate("043794", 2023, dispersion::sd1::Class::Two),
    },
    Figure {
        key: "dispersion/cleveland-heights-class2-rate-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Cleveland Heights-University Heights effective Class II rate, TY2024, in mills",
        pinned: 84.6313,
        tolerance: 0.0005,
        compute: |_| sd1_class_rate("043794", 2024, dispersion::sd1::Class::Two),
    },
    Figure {
        key: "dispersion/toledo-classroom-share-percentile",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Where Toledo City's classroom share sits among the 606 districts, as a percentile",
        pinned: 18.512,
        tolerance: 0.05,
        compute: |i| i.pair.toledo.classroom_share_percentile,
    },
    Figure {
        key: "dispersion/perrysburg-classroom-share-percentile",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "And where Perrysburg Exempted Village's sits",
        pinned: 95.041,
        tolerance: 0.05,
        compute: |i| i.pair.perrysburg.classroom_share_percentile,
    },
    Figure {
        key: "dispersion/fy2016-step-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose state revenue per pupil fell more than a fifth across FY2016 and \
                stayed down, on the column as published \u{2014} which charges each district its \
                own community-school deduct",
        pinned: 27.0,
        tolerance: 0.0,
        compute: |i| i.pair.step.iter().filter(|s| s.1 < -0.20).count() as f64,
    },
    Figure {
        key: "dispersion/fy2016-step-pupil-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The share of the panel's pupils those districts hold, on the same published \
                column",
        pinned: 0.06700,
        tolerance: 0.0005,
        compute: |i| {
            let all: f64 = i.pair.step.iter().map(|s| s.2).sum();
            i.pair
                .step
                .iter()
                .filter(|s| s.1 < -0.20)
                .map(|s| s.2)
                .sum::<f64>()
                / all
        },
    },
    // What the money was spent on, entered into the model that only knew how much. The coefficients
    // are standardised — standard deviations of outcome per standard deviation of predictor — so
    // that a dollar figure and a percentage-point share can be read against each other at all. The
    // negative ones follow this manifest's convention: exported as magnitudes with the direction in
    // the key, because `numerals()` does not read a sign.
    Figure {
        key: "dispersion/classroom-spending-on-growth",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Classroom instruction per pupil against the Progress effect size, standardized, \
                with non-classroom spending and five controls",
        pinned: 0.2432,
        tolerance: 0.0005,
        compute: |i| i.composition.split.standardized[0],
    },
    Figure {
        key: "dispersion/nonclassroom-spending-on-growth-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Non-classroom spending per pupil against the Progress effect size in the same \
                model \u{2014} negative, and not distinguishable from zero",
        pinned: 0.0320,
        tolerance: 0.0005,
        compute: |i| i.composition.split.standardized[1].abs(),
    },
    Figure {
        key: "dispersion/classroom-share-on-growth",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Classroom share of operating spending against the Progress effect size, holding \
                total spending and five controls fixed",
        pinned: 0.1215,
        tolerance: 0.0005,
        compute: |i| i.composition.on_growth.standardized[1],
    },
    Figure {
        key: "dispersion/classroom-share-on-level",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same share against the Performance Index, where the level of spending runs \
                the other way",
        pinned: 0.0948,
        tolerance: 0.0005,
        compute: |i| i.composition.on_level.standardized[1],
    },
    Figure {
        key: "dispersion/spending-level-on-level-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Operating spending per pupil against the Performance Index in the model that also \
                carries the classroom share \u{2014} negative",
        pinned: 0.0562,
        tolerance: 0.0005,
        compute: |i| i.composition.on_level.standardized[0].abs(),
    },
    Figure {
        key: "dispersion/instruction-on-growth",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Instruction per pupil against the Progress effect size, all nine published \
                functions entered at once",
        pinned: 0.1944,
        tolerance: 0.0005,
        compute: |i| i.composition.functions.standardized[0],
    },
    Figure {
        key: "dispersion/plant-maintenance-on-growth-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Operations and maintenance of plant in the same model \u{2014} negative, and the \
                only function that is reliably so",
        pinned: 0.1259,
        tolerance: 0.0005,
        compute: |i| i.composition.functions.standardized[5].abs(),
    },
    Figure {
        key: "dispersion/pupil-transportation-on-growth-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Pupil transportation in the same model \u{2014} the corpus's own example, and not \
                distinguishable from zero",
        pinned: 0.0346,
        tolerance: 0.0005,
        compute: |i| i.composition.functions.standardized[6].abs(),
    },
    Figure {
        key: "dispersion/median-classroom-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Median district's classroom share of operating spending, FY2025",
        pinned: 0.6700,
        tolerance: 0.0005,
        compute: |i| {
            median_interpolated(
                i.composition
                    .districts
                    .iter()
                    .map(|d| d.classroom_share() / 100.0),
            )
            .expect("districts report a classroom share")
        },
    },
    Figure {
        key: "dispersion/classroom-share-against-spending-negative",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Correlation between the classroom share and operating spending per pupil \
                \u{2014} negative: spending more buys a smaller classroom fraction",
        pinned: 0.3371,
        tolerance: 0.0005,
        compute: |i| {
            let shares: Vec<f64> = i
                .composition
                .districts
                .iter()
                .map(dispersion::composition::District::classroom_share)
                .collect();
            let totals: Vec<f64> = i.composition.districts.iter().map(|d| d.operating).collect();
            dispersion::wealth_neutrality(&shares, &totals)
                .expect("paired series")
                .correlation
                .abs()
        },
    },
    // The same statistic as the line above, computed the way 20 U.S.C. 6337 computes it, so that
    // 0.2016 finally has something to be read against. Enrolment-weighted, on the Census Bureau's
    // current spending for FY2022 rather than the department's operating expenditure for FY2024,
    // and over the comparable agencies only — see `dispersion::equity_factor`, which says at
    // length why that filter is not optional here.
    Figure {
        key: "dispersion/ohio-equity-factor",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Ohio's Education Finance Incentive Grant equity factor, FY2022",
        pinned: 0.19873,
        tolerance: 0.0005,
        compute: |i| equity_of(i, "OH").factor,
    },
    Figure {
        key: "dispersion/ohio-equity-factor-rank",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Where Ohio's equity factor ranks among the 51 jurisdictions, widest spread first",
        pinned: 9.0,
        tolerance: 0.0,
        compute: |i| {
            i.equity
                .iter()
                .position(|s| s.state == "OH")
                .expect("the national panel carries Ohio") as f64
                + 1.0
        },
    },
    Figure {
        key: "dispersion/median-state-equity-factor",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The median jurisdiction's equity factor, FY2022",
        pinned: 0.15818,
        tolerance: 0.0005,
        compute: |i| {
            let mut factors: Vec<f64> = i.equity.iter().map(|s| s.factor).collect();
            factors.sort_by(f64::total_cmp);
            factors[factors.len() / 2]
        },
    },
    Figure {
        key: "dispersion/ohio-equity-factor-distance-to-band-edge",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How far Ohio's equity factor sits below the 0.20 edge where the within-state \
                poverty ladder steepens",
        pinned: 0.00127,
        tolerance: 0.0005,
        compute: |i| equity_of(i, "OH").distance_to_edge(),
    },
    Figure {
        key: "dispersion/ohio-equity-factor-poverty-adjusted",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Ohio's equity factor with the statutory 1.4 poverty weight over-applied to its \
                economically disadvantaged count — the low end of the bracket",
        pinned: 0.16840,
        tolerance: 0.0005,
        compute: |i| i.equity_bracket.0,
    },
    Figure {
        key: "dispersion/ohio-efig-rate-against-a-median-state",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "How far Ohio's `1.30 minus equity factor` per-child rate falls below a median \
                jurisdiction's",
        pinned: 0.0355,
        tolerance: 0.0005,
        compute: |i| {
            let mut factors: Vec<f64> = i.equity.iter().map(|s| s.factor).collect();
            factors.sort_by(f64::total_cmp);
            let median = dispersion::equity_factor::STATE_RATE_CONSTANT - factors[factors.len() / 2];
            1.0 - equity_of(i, "OH").state_rate() / median
        },
    },
    Figure {
        key: "dispersion/operating-expenditure-restricted-range-ratio",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "P95 over P5 of operating expenditure per pupil, FY2024 — the restricted range \
                ratio, which is the federal range ratio plus one",
        pinned: 1.8436,
        tolerance: 0.0005,
        compute: |i| operating_dispersion(i).restricted_range_ratio,
    },
    Figure {
        key: "dispersion/state-aid-falls-with-property-wealth",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How strongly state aid per pupil falls as valuation per pupil rises, FY2024 — \
                the magnitude of a negative correlation",
        pinned: 0.5483,
        tolerance: 0.0005,
        compute: |i| {
            let (wealth, aid) = dispersion::profile::paired(
                &i.profile,
                |d| d.valuation_per_pupil,
                |d| d.state_revenue_per_pupil,
            );
            dispersion::wealth_neutrality(&wealth, &aid)
                .expect("a paired series")
                .correlation
                .abs()
        },
    },
    Figure {
        key: "dispersion/state-aid-rises-with-poverty",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How strongly state aid per pupil rises with the economically disadvantaged \
                share, FY2024 — the finding that Ohio targets poverty better than property",
        pinned: 0.6323,
        tolerance: 0.0005,
        compute: |i| {
            let (poverty, aid) = dispersion::profile::paired(
                &i.profile,
                |d| d.economically_disadvantaged,
                |d| d.state_revenue_per_pupil,
            );
            dispersion::wealth_neutrality(&poverty, &aid)
                .expect("a paired series")
                .correlation
        },
    },
    // `metric/performance-index`. The dominant fact about Ohio's attainment measure is poverty,
    // and the node's whole argument is a table of correlations — every one of which was computed
    // in a test file on a private parser until #157.
    Figure {
        key: "dispersion/performance-index-tracks-poverty",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How strongly the Performance Index falls with the profile report's economically \
                disadvantaged share — the magnitude of a negative correlation",
        pinned: 0.84596,
        tolerance: 0.0005,
        compute: |i| {
            outcome_correlation(
                i,
                |_, p| p?.economically_disadvantaged,
                |c| c.performance_index,
            )
        },
    },
    Figure {
        key: "dispersion/performance-index-variance-poverty-explains",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The share of cross-district variance in the Performance Index that the \
                disadvantaged share accounts for",
        pinned: 0.71564,
        tolerance: 0.0005,
        compute: |i| {
            let r = outcome_correlation(
                i,
                |_, p| p?.economically_disadvantaged,
                |c| c.performance_index,
            );
            r * r
        },
    },
    Figure {
        key: "dispersion/performance-index-tracks-the-top-coded-poverty-measure",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same against the report card's own disadvantaged share, which community \
                eligibility top-codes — the weaker association censoring predicts",
        pinned: 0.73434,
        tolerance: 0.0005,
        compute: |i| {
            outcome_correlation(
                i,
                |c, _| c.economically_disadvantaged,
                |c| c.performance_index,
            )
        },
    },
    // `accountability-regime/ohio-report-card`. The achievement component is awarded on the Index
    // over a statewide maximum refitted every year, so the rating is a share and the Index is a
    // level. Bound here because the whole finding is a comparison of two years of a denominator,
    // and a report-card refresh moves both ends of it without touching a word of the prose.
    Figure {
        key: "dispersion/achievement-maximum-2425",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The statewide achievement denominator for 2024-25 \u{2014} the average of the \
                highest two per cent of district Performance Index scores, as published",
        pinned: 109.8,
        tolerance: 0.05,
        compute: |_| {
            let published: Vec<f64> = dispersion::report_card::report_cards()
                .iter()
                .filter_map(|c| c.performance_index_maximum)
                .collect();
            assert!(
                published.windows(2).all(|w| w[0] == w[1]),
                "the maximum is one statewide number and this file no longer says so"
            );
            published[0]
        },
    },
    Figure {
        key: "dispersion/achievement-maximum-2223",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same denominator two years earlier, recomputed because the department \
                publishes the maximum for the current year alone",
        pinned: 108.8,
        tolerance: 0.05,
        compute: |_| {
            achievement_denominator(
                dispersion::report_card::report_cards()
                    .iter()
                    .filter_map(|c| c.performance_index_earliest)
                    .collect(),
            )
        },
    },
    Figure {
        key: "dispersion/achievement-top-districts-averaged",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "How many districts the statute\u{2019}s highest two per cent resolves to \u{2014} \
                the ceiling of two per cent of 607, and the only count that reproduces the \
                published maximum",
        pinned: 13.0,
        tolerance: 0.0,
        compute: |_| (dispersion::report_card::report_cards().len() * 2).div_ceil(100) as f64,
    },
    Figure {
        key: "dispersion/districts-rising-on-index-and-falling-on-share",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts that improved on the Performance Index between 2022-23 and 2024-25 and \
                declined as a share of the year's maximum \u{2014} the cost of an annually \
                refitted denominator",
        pinned: 121.0,
        tolerance: 0.0,
        compute: |_| {
            let rows = dispersion::report_card::report_cards();
            // The published maximum for the current year and the recomputed one for the earlier
            // year, which is the only pair available: the department publishes the maximum for
            // the year the card covers and no other. Recomputing *both* is the obvious
            // alternative and is wrong here — it would divide 2024-25 by 109.8077 where the
            // department divided by 109.8, and the count is decided at the fifth decimal place.
            // `crates/dispersion/tests/the_weights_behind_the_index.rs` makes the same choice and
            // pins how little room there is.
            let then = achievement_denominator(
                rows.iter().filter_map(|c| c.performance_index_earliest).collect(),
            );
            rows.iter()
                .filter(|c| {
                    match (
                        c.performance_index_earliest,
                        c.performance_index,
                        c.performance_index_maximum,
                    ) {
                        (Some(before), Some(after), Some(now)) => {
                            after > before && after / now <= before / then
                        }
                        _ => false,
                    }
                })
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/achievement-denominator-drift",
        owner: "crates/dispersion",
        // Percentage points as a `Ratio`, and the two guards between them left no other choice.
        // `Share` refuses anything under 0.02, because a share that small would survive its own
        // hundredfold typo — and 0.00919 is under it. `Ratio` then refuses any prose numeral
        // carrying a `%`, on the reading that a percent sign means the author meant a share. So a
        // growth rate below two per cent, written with the sign, fits neither unit. The prose
        // spells the words instead, which is this node's style for the statute's own "two per
        // cent" anyway. If a third sub-percent rate wants binding, the gap is worth a unit rather
        // than a third comment like this one.
        unit: Unit::Ratio,
        label: "How far the achievement denominator rose between 2022-23 and 2024-25, in per \
                cent \u{2014} the amount every district\u{2019}s share fell relative to its own \
                index, and the robust half of the finding the 121 counts",
        pinned: 0.919,
        tolerance: 0.005,
        compute: |_| {
            let rows = dispersion::report_card::report_cards();
            let then = achievement_denominator(
                rows.iter().filter_map(|c| c.performance_index_earliest).collect(),
            );
            let now = rows
                .iter()
                .find_map(|c| c.performance_index_maximum)
                .expect("a published maximum");
            (now / then - 1.0) * 100.0
        },
    },
    Figure {
        key: "dispersion/achievement-modal-rating-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts holding the most common achievement star rating \u{2014} the number \
                R.C. 3302.03(D)(4)(b) requires stay under half the state",
        pinned: 227.0,
        tolerance: 0.0,
        compute: |_| modal_achievement_rating().0 as f64,
    },
    Figure {
        key: "dispersion/achievement-modal-rating-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The same as a share of the rated districts \u{2014} how much room the statute's \
                distributional constraint actually has",
        pinned: 0.37397,
        tolerance: 0.0005,
        compute: |_| {
            let (modal, rated) = modal_achievement_rating();
            modal as f64 / rated as f64
        },
    },
    Figure {
        key: "dispersion/report-card-buildings",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings on the 2024-25 report card \u{2014} the population federal \
                identification selects from, and the denominator every share below is taken over",
        pinned: 3318.0,
        tolerance: 0.0,
        compute: |_| dispersion::building::buildings().len() as f64,
    },
    Figure {
        key: "dispersion/buildings-rated-on-achievement",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings the department gave a Performance Index and a star \u{2014} 167 fewer \
                than it lists, and the population a rank order can be taken over",
        pinned: 3151.0,
        tolerance: 0.0,
        compute: |_| dispersion::building::by_index().len() as f64,
    },
    Figure {
        key: "dispersion/identifications",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Federal identifications across the three tiers, every one of which names a \
                building the report card carries",
        pinned: 408.0,
        tolerance: 0.0,
        compute: |_| identified_buildings().len() as f64,
    },
    Figure {
        key: "dispersion/csi-identified-since-2018",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Comprehensive Support schools still carrying a 2018 identification \u{2014} \
                seven years against exit criteria that allow three",
        pinned: 100.0,
        tolerance: 0.0,
        compute: |_| {
            comprehensive_support()
                .iter()
                .filter(|(i, _)| i.year_identified == "2018")
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/csi-2018-cohort-chronic-absenteeism-median",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median chronic absenteeism in that cohort, in percentage points \u{2014} what \
                distinguishes the schools that have not exited, and it is not the index",
        pinned: 80.7,
        tolerance: 0.05,
        compute: |_| {
            median_upper_middle(
                comprehensive_support()
                    .iter()
                    .filter(|(i, _)| i.year_identified == "2018")
                    .filter_map(|(_, b)| b.chronic_absenteeism),
            )
            .expect("the 2018 cohort reports chronic absenteeism")
        },
    },
    Figure {
        key: "dispersion/building-chronic-absenteeism-median",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Median chronic absenteeism across every building in the state, in percentage \
                points \u{2014} the comparison the cohort figure is only meaningful against",
        pinned: 20.8,
        tolerance: 0.05,
        compute: |_| {
            median_upper_middle(
                dispersion::building::buildings()
                    .iter()
                    .filter_map(|b| b.chronic_absenteeism),
            )
            .expect("buildings report chronic absenteeism")
        },
    },
    Figure {
        key: "dispersion/csi-escalated-above-two-stars",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Comprehensive Support schools rated three stars or better \u{2014} every one of \
                which arrived through a subgroup rather than by performing in the bottom 5%",
        pinned: 11.0,
        tolerance: 0.0,
        compute: |_| {
            comprehensive_support()
                .iter()
                .filter(|(_, b)| b.achievement_stars.is_some_and(|s| s >= 3.0))
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/csi-identification-overlap-band",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings between the lowest Performance Index on no federal list and the \
                highest on the Comprehensive Support list \u{2014} the band inside which the \
                published rating does not say who is identified",
        pinned: 1958.0,
        tolerance: 0.0,
        compute: |_| {
            let listed = federally_listed();
            let in_csi: BTreeSet<String> =
                comprehensive_support().into_iter().map(|(_, b)| b.irn).collect();
            let rated = dispersion::building::by_index();
            let floor = rated
                .iter()
                .filter(|b| !listed.contains(&b.irn))
                .map(building_index)
                .fold(f64::MAX, f64::min);
            let ceiling = rated
                .iter()
                .filter(|b| in_csi.contains(&b.irn))
                .map(building_index)
                .fold(f64::MIN, f64::max);
            rated.iter().filter(|b| (floor..=ceiling).contains(&building_index(b))).count() as f64
        },
    },
    Figure {
        key: "dispersion/csi-contested-index-values",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Published Performance Index values carrying both a Comprehensive Support school \
                and a building on no federal list \u{2014} exact agreement no threshold on the \
                index can separate",
        pinned: 113.0,
        tolerance: 0.0,
        compute: |_| {
            let listed = federally_listed();
            let in_csi: BTreeSet<String> =
                comprehensive_support().into_iter().map(|(_, b)| b.irn).collect();
            let mut at_value: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for building in dispersion::building::by_index() {
                let index = building_index(&building);
                at_value.entry(format!("{index:.1}")).or_default().push(building.irn);
            }
            at_value
                .values()
                .filter(|group| {
                    group.iter().any(|irn| in_csi.contains(irn))
                        && group.iter().any(|irn| !listed.contains(irn))
                })
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/one-star-buildings",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings Ohio rates one star on achievement \u{2014} the state's own \
                worst-rated population, and not the population the federal list holds",
        pinned: 347.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::building::buildings()
                .iter()
                .filter(|b| b.achievement_stars == Some(1.0))
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/one-star-buildings-on-no-federal-list",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "One-star buildings on none of the three federal lists \u{2014} nearly half the \
                state's worst-rated buildings, outside the regime that identifies on that rating",
        pinned: 164.0,
        tolerance: 0.0,
        compute: |_| {
            let listed = federally_listed();
            dispersion::building::buildings()
                .iter()
                .filter(|b| b.achievement_stars == Some(1.0) && !listed.contains(&b.irn))
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/anton-grdina-rank",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Where the corpus's worst-performing exemplar building ranks on the published \
                Performance Index \u{2014} the bottom one per cent, and on no federal list",
        pinned: 23.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::building::by_index()
                .iter()
                .position(|b| b.irn == "000828")
                .expect("Anton Grdina is rated") as f64
                + 1.0
        },
    },
    Figure {
        key: "dispersion/buildings-below-anton-grdina-identified",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "How many of the 22 buildings scoring below it are federally identified \u{2014} \
                what makes its own absence a question about eligibility rather than performance",
        pinned: 18.0,
        tolerance: 0.0,
        compute: |_| {
            let listed = federally_listed();
            let rated = dispersion::building::by_index();
            let rank = rated
                .iter()
                .position(|b| b.irn == "000828")
                .expect("Anton Grdina is rated");
            rated[..rank].iter().filter(|b| listed.contains(&b.irn)).count() as f64
        },
    },
    Figure {
        key: "dispersion/csi-past-the-three-year-exit",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Comprehensive Support schools identified more than three years ago \u{2014} the \
                population the sixteen-rung intervention ladder can reach today",
        pinned: 127.0,
        tolerance: 0.0,
        compute: |_| past_the_three_year_exit().len() as f64,
    },
    Figure {
        key: "dispersion/csi-past-the-exit-pupils",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Pupils enrolled in those schools \u{2014} a headcount off the report card, not an \
                average daily membership",
        pinned: 50086.0,
        tolerance: 0.0,
        compute: |_| {
            past_the_three_year_exit().iter().filter_map(|(_, b)| b.enrollment).sum()
        },
    },
    Figure {
        key: "dispersion/csi-past-the-exit-as-their-own-agency",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "How many of them are their own local education agency \u{2014} already outside a \
                school district, so the conversion and merger rungs have nowhere to move them",
        pinned: 82.0,
        tolerance: 0.0,
        compute: |_| {
            past_the_three_year_exit()
                .iter()
                .filter(|(i, _)| i.building_irn == i.lea_irn)
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/csi-past-the-exit-pupils-outside-a-district",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Pupils in those self-operating schools \u{2014} three fifths of the population \
                the ladder reaches",
        pinned: 30085.0,
        tolerance: 0.0,
        compute: |_| {
            past_the_three_year_exit()
                .iter()
                .filter(|(i, _)| i.building_irn == i.lea_irn)
                .filter_map(|(_, b)| b.enrollment)
                .sum()
        },
    },
    Figure {
        key: "project/lsc-education-greenbooks",
        owner: "crates/project",
        unit: Unit::Count,
        label: "LSC education analyses committed \u{2014} one per enacted budget act from the \
                124th General Assembly to the 135th, and the only source the charge-off's last \
                two eras are stated in",
        pinned: 12.0,
        tolerance: 0.0,
        compute: |_| project::greenbook::greenbooks().len() as f64,
    },
    Figure {
        key: "project/evidence-based-model-local-share-mills",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The local share the Evidence-Based Model charged, in mills \u{2014} one rate \
                against two bases, split by whether a district sits at the twenty-mill floor",
        pinned: 22.0,
        tolerance: 0.0005,
        compute: |_| {
            mills_before(
                &evidence_based_local_share(),
                "(2.2%) of total taxable valuation",
            )
        },
    },
    Figure {
        key: "project/prior-law-non-base-cost-charge-off-mills",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The second charge-off before FY2010, in mills \u{2014} special education, \
                career-technical education and transportation, which the corpus's series omits",
        pinned: 3.3,
        tolerance: 0.0005,
        compute: |_| {
            mills_before(
                &evidence_based_local_share(),
                "(0.33%) of their recognized",
            )
        },
    },
    Figure {
        key: "project/evidence-based-model-exempt-value-threshold",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share of potential taxable value a district had to have exempted before the \
                Evidence-Based Model took the excess off its valuation",
        pinned: 0.25,
        tolerance: 0.0005,
        compute: |_| {
            number_after(
                &project::greenbook::greenbook("hb1").flat(),
                "for districts with more than ",
            ) / 100.0
        },
    },
    Figure {
        key: "project/bridge-formula-exempt-value-threshold",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share of potential value above which the FY2014 formula took exempt value off \
                the three-year average valuation, as LSC prints its adjusted valuation",
        pinned: 0.30,
        tolerance: 0.0005,
        compute: |_| {
            number_after(
                &project::greenbook::greenbook("hb59").flat(),
                "(Exempt property value - ",
            )
        },
    },
    Figure {
        key: "project/development-exemptions-outside-certified-exempt-value",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Exemption authorities R.C. 3317.021(A)(4)(b) subtracts from the exempt value the \
                Tax Commissioner certifies \u{2014} tax increment financing, community \
                reinvestment areas and enterprise zones among them",
        pinned: 12.0,
        tolerance: 0.0,
        compute: |_| development_exemptions_carved_out().len() as f64,
    },
    Figure {
        key: "project/bridge-formula-implied-charge-off-low",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The lowest charge-off rate the Bridge formula's state share index implies, in \
                mills, at FY2014 \u{2014} the bottom of a spread that replaced a uniform rate",
        pinned: 11.3,
        tolerance: 0.0005,
        compute: |_| mills_before(&bridge_implied_charge_off(), "to 22.9 mills"),
    },
    Figure {
        key: "project/bridge-formula-implied-charge-off-high",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The highest, excluding outlier districts \u{2014} twice the lowest, which is what \
                stops the average below from being a rate",
        pinned: 22.9,
        tolerance: 0.0005,
        compute: |_| {
            mills_before(
                &bridge_implied_charge_off(),
                "(excluding several outlier districts)",
            )
        },
    },
    Figure {
        key: "project/bridge-formula-implied-charge-off-average",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statewide average of that spread at FY2014, in mills \u{2014} the number \
                secondary reporting rounds to twenty and states as though it were legislated",
        pinned: 20.6,
        tolerance: 0.0005,
        compute: |_| mills_before(&bridge_implied_charge_off(), "Targeted Assistance"),
    },
    Figure {
        key: "project/edchoice-full-award-ceiling",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Family income, as a multiple of the federal poverty guidelines, at or below which \
                the EdChoice Expansion pays its full base amount",
        pinned: 4.5,
        tolerance: 0.0,
        compute: |_| project::scholarship::FULL_AWARD_CEILING,
    },
    Figure {
        key: "project/edchoice-minimum-award-threshold",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "And where the award stops falling \u{2014} 7.82 times poverty, derived from the \
                statute's own decay rate and its ten per cent floor, and stated nowhere in it",
        pinned: 7.82193,
        tolerance: 0.00001,
        compute: |_| project::scholarship::minimum_award_threshold(),
    },
    Figure {
        key: "project/edchoice-award-at-five-hundred-and-fifty-per-cent",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a kindergarten-through-eight student at 550% of poverty is awarded \u{2014} \
                half the base, because the curve halves for every further hundred points",
        pinned: 2750.0,
        tolerance: 0.005,
        compute: |_| {
            project::scholarship::expansion_award(project::scholarship::EDCHOICE_BASE_K8, 5.5)
        },
    },
    Figure {
        key: "project/edchoice-minimum-award-k8",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The smallest EdChoice Expansion award for grades kindergarten through eight \
                \u{2014} a tenth of the base, and what every family above 782% of poverty gets",
        pinned: 550.0,
        tolerance: 0.005,
        compute: |_| {
            project::scholarship::expansion_award(project::scholarship::EDCHOICE_BASE_K8, 100.0)
        },
    },
    Figure {
        key: "project/jon-peterson-award-severest-category",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the Jon Peterson formula computes for a category six student before its own \
                ceiling \u{2014} $7,190 plus the largest supplement",
        pinned: 39122.0,
        tolerance: 0.005,
        compute: |_| {
            project::scholarship::JON_PETERSON_BASE + project::scholarship::JON_PETERSON_SUPPLEMENTS[5]
        },
    },
    // ---- the Jon Peterson series, FY2023 through FY2025 ---------------------------------------
    //
    // The programme's own annual report for two years plus the consolidated report's section for a
    // third, which is the only participation series any scholarship programme has between FY2013
    // and FY2025. Read off `scholarship::jpsn`'s two fixtures rather than retyped, so that a
    // re-extraction that changed a figure reddens the prose quoting it.
    Figure {
        key: "project/jpsn-participation-fy2023",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Children the Jon Peterson program served in FY2023, the first year of the \
                series the department's own annual report gives",
        pinned: 8186.0,
        tolerance: 0.0,
        compute: |_| {
            project::scholarship::jpsn::editions()[&FiscalYear(2023)].students
        },
    },
    Figure {
        key: "project/jpsn-participation-fy2024",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Children the program served in FY2024 \u{2014} the one fiscal year the \
                department and the Legislative Service Commission both describe",
        pinned: 8551.0,
        tolerance: 0.0,
        compute: |_| {
            project::scholarship::jpsn::editions()[&FiscalYear(2024)].students
        },
    },
    Figure {
        key: "project/jpsn-series-first-change",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The program's first published year-on-year change in participation, FY2023 to \
                FY2024 \u{2014} it slows to 1.5% the year after",
        pinned: 0.044_588_321_524_554_164,
        tolerance: 0.000_1,
        compute: |_| {
            let editions = project::scholarship::jpsn::editions();
            editions[&FiscalYear(2024)].students / editions[&FiscalYear(2023)].students - 1.0
        },
    },
    Figure {
        key: "project/jpsn-expenditure-fy2023",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the program spent in FY2023 \u{2014} the one total the department states in \
                words, and it equals the sum of its own six category figures to the cent",
        pinned: 81_773_133.70,
        tolerance: 0.005,
        compute: |_| {
            project::scholarship::jpsn::spending(FiscalYear(2023)).expect("FY2023 charts six")
        },
    },
    Figure {
        key: "project/jpsn-expenditure-fy2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the program spent in FY2024, summed from a chart the edition never totals \
                \u{2014} it rounds to the about $95.4 million LSC publishes for the same year",
        pinned: 95_362_957.53,
        tolerance: 0.005,
        compute: |_| {
            project::scholarship::jpsn::spending(FiscalYear(2024)).expect("FY2024 charts six")
        },
    },
    Figure {
        key: "project/jpsn-lsc-provider-gap",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many more approved providers the department counts for FY2024 than LSC does \
                \u{2014} LSC's 454 falls between the department's own FY2023 and FY2024 counts",
        pinned: 46.0,
        tolerance: 0.0,
        compute: |_| {
            let department = project::scholarship::jpsn::editions()[&FiscalYear(2024)].providers;
            let lsc = project::scholarship::bounds::of(
                project::scholarship::jpsn::PROGRAM,
                project::scholarship::bounds::Measure::Providers,
            )
            .into_iter()
            .find(|bound| bound.source == "dew-redbook")
            .expect("the census holds LSC's FY2024 provider count")
            .value;
            department - lsc
        },
    },
    Figure {
        key: "project/jon-peterson-ceiling-haircut",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How much the unindexed $34,000 ceiling takes off that award \u{2014} the ceiling \
                already binds the severest category, before any year of indexing",
        pinned: 5122.0,
        tolerance: 0.005,
        compute: |_| {
            project::scholarship::JON_PETERSON_BASE
                + project::scholarship::JON_PETERSON_SUPPLEMENTS[5]
                - project::scholarship::jon_peterson_award(6)
        },
    },
    Figure {
        key: "project/dpia-amount-before-the-plan",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The per-pupil economically disadvantaged amount the Fair School Funding Plan \
                replaced \u{2014} what $422 was raised from, and the only prior value the corpus \
                holds",
        pinned: 272.0,
        tolerance: 0.005,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb110").flat(),
                "with the base per-pupil amount increased from ",
            )
        },
    },
    Figure {
        key: "project/gifted-identification-before-the-plan",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The per-pupil gifted identification rate before the plan raised it to $24 \
                \u{2014} a more-than-fourfold increase, and the rate a series would start from",
        pinned: 5.5,
        tolerance: 0.005,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb110").flat(),
                "gifted identification funds from ",
            )
        },
    },
    Figure {
        key: "project/districts-at-the-five-per-cent-floor-fy2024",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the minimum state share reached in FY2024, the first year at ten per \
                cent \u{2014} what makes the floor a live parameter rather than a formality",
        pinned: 55.0,
        tolerance: 0.0,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb33").flat(),
                "The minimum state share percentage applies to an estimated ",
            )
        },
    },
    Figure {
        key: "project/districts-at-the-five-per-cent-floor-fy2025",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And in FY2025 \u{2014} thirteen more districts in one year, on a floor that did \
                not move",
        pinned: 68.0,
        tolerance: 0.0,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb33").flat(),
                "districts in FY 2024 and ",
            )
        },
    },
    Figure {
        key: "project/transportation-floor-fy2023",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The minimum transportation state share in FY2023, in percentage points \u{2014} \
                the first term of a schedule that reaches fifty per cent in FY2027",
        pinned: 33.33,
        tolerance: 0.005,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb33").flat(),
                "The minimum state share for transportation increases from ",
            )
        },
    },
    Figure {
        key: "project/analyses-stating-the-preschool-flat-grant",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Consecutive enacted budget analyses stating the $4,000 preschool grant and its \
                half-day multiplier \u{2014} FY2014 through FY2025, across a change of funding \
                regime",
        pinned: 6.0,
        tolerance: 0.0,
        compute: |_| {
            project::greenbook::greenbooks()
                .iter()
                .filter(|book| book.flat().contains("$4,000 for each preschool"))
                .count() as f64
        },
    },
    Figure {
        key: "project/foundation-funding-missed-in-fy2020",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How far foundation funding fell below its enacted FY2020 appropriation \u{2014} \
                the year the guarantee's base is defined to exclude the reductions from",
        pinned: 254956619.56,
        tolerance: 0.005,
        compute: |_| {
            let (enacted, actual) = foundation_in(2020);
            enacted - actual
        },
    },
    Figure {
        key: "project/foundation-funding-missed-in-fy2020-share",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same as a share of the appropriation, in percentage points \u{2014} against a \
                band of one point either way in every ordinary year of the two formula regimes",
        pinned: 3.67,
        tolerance: 0.005,
        compute: |_| {
            let (enacted, actual) = foundation_in(2020);
            (enacted - actual) / enacted * 100.0
        },
    },
    Figure {
        key: "dispersion/the-two-poverty-measures-against-each-other",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How closely Ohio's two economically-disadvantaged shares track each other — \
                closely enough to look interchangeable and not closely enough to be",
        pinned: 0.82273,
        tolerance: 0.0005,
        compute: |i| {
            outcome_correlation(
                i,
                |_, p| p?.economically_disadvantaged,
                |c| c.economically_disadvantaged,
            )
        },
    },
    Figure {
        key: "dispersion/districts-at-the-report-card-poverty-ceiling",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts the report card places at exactly 100% economically disadvantaged",
        pinned: 87.0,
        tolerance: 0.0,
        compute: |i| {
            i.outcomes
                .iter()
                .filter(|(c, _)| c.economically_disadvantaged.is_some_and(|v| v >= 99.95))
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/districts-at-the-profile-poverty-ceiling",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts the profile report places at 100% — the same ceiling on the \
                uncensored measure, and a third as many",
        pinned: 37.0,
        tolerance: 0.0,
        compute: |i| {
            i.profile
                .iter()
                .filter(|d| d.economically_disadvantaged.is_some_and(|v| v >= 0.9995))
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/performance-index-tracks-the-adm-weight-ratio",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How strongly the Performance Index falls with the weighted-over-headcount ADM \
                ratio — which is why dividing spending by the weighted count removes the signal",
        pinned: 0.74455,
        tolerance: 0.0005,
        compute: |i| outcome_correlation(i, |c, _| c.weight_ratio(), |c| c.performance_index),
    },
    Figure {
        key: "dispersion/performance-index-tracks-spending-per-headcount-pupil",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The Performance Index against FY2025 operating expenditure per *headcount* \
                pupil — the divisor that leaves the association visible",
        pinned: 0.33652,
        tolerance: 0.0005,
        compute: |i| outcome_correlation(i, |c, _| c.per_enrolled_pupil(), |c| c.performance_index),
    },
    Figure {
        key: "dispersion/performance-index-tracks-spending-per-weighted-pupil",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The same on the department's published divisor, the weighted count — near zero, \
                which is the published finding this corpus disagrees with",
        pinned: 0.01552,
        tolerance: 0.0005,
        compute: |i| outcome_correlation(i, |c, _| c.per_equivalent_pupil, |c| c.performance_index),
    },
    Figure {
        key: "dispersion/performance-index-tracks-federal-spending-per-pupil",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The Performance Index against federal expenditure per equivalent pupil — OCG \
                White Paper 013's strongest reported finding",
        pinned: 0.55764,
        tolerance: 0.0005,
        compute: |i| {
            outcome_correlation(
                i,
                |c, _| c.per_equivalent_pupil_federal,
                |c| c.performance_index,
            )
        },
    },
    Figure {
        key: "dispersion/attainment-against-growth",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The Performance Index against the value-added effect size — related, and far \
                from interchangeable",
        pinned: 0.37525,
        tolerance: 0.0005,
        compute: |i| outcome_correlation(i, |c, _| c.progress_effect_size, |c| c.performance_index),
    },
    // The twenty-mill floor, from the two tables that measure it. `parameter/twenty-mill-floor`
    // is the node; the count of districts sitting on the floor is the corpus's answer to what it
    // recorded for a long time as a first-order open question.
    Figure {
        key: "dispersion/profile-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Traditional districts in the FY2024 District Profile Report",
        pinned: 606.0,
        tolerance: 0.0,
        compute: |i| i.profile.len() as f64,
    },
    Figure {
        key: "dispersion/districts-at-the-twenty-mill-floor",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate sits exactly on the twenty-mill floor, \
                TY2023",
        pinned: 170.0,
        tolerance: 0.0,
        compute: |i| {
            i.profile
                .iter()
                .filter(|d| d.at_twenty_mill_floor())
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/share-at-the-twenty-mill-floor",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The same, as a share of the districts reporting a rate",
        pinned: 0.2805,
        tolerance: 0.0001,
        compute: |i| {
            let at = i
                .profile
                .iter()
                .filter(|d| d.at_twenty_mill_floor())
                .count();
            at as f64 / i.profile.len() as f64
        },
    },
    Figure {
        // `< 20.5` and not `|m - 20| < 0.5`, which is what the prose's "within half a mill" reads
        // as and gives 60 rather than 63: three of the twenty districts *below* the floor sit
        // more than half a mill under it. The count the node states is this one, so this is what
        // is exported — the looser sentence is the thing that would have to move, not the figure.
        key: "dispersion/districts-at-or-against-the-twenty-mill-floor",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts whose effective Class I rate is below 20.5 mills — at the floor or \
                close enough that reduction factors barely operate",
        pinned: 233.0,
        tolerance: 0.0,
        compute: |i| {
            i.profile
                .iter()
                .filter(|d| d.effective_class1_millage.is_some_and(|m| m < 20.5))
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/districts-below-the-twenty-mill-floor",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts reporting an effective Class I rate below twenty mills, TY2023",
        pinned: 20.0,
        tolerance: 0.0,
        compute: |i| {
            i.profile
                .iter()
                .filter(|d| d.below_twenty_mill_floor())
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/districts-that-never-voted-twenty-mills",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts below the floor because their voters never approved twenty mills — the \
                condition `millage`'s own guard encodes",
        pinned: 6.0,
        tolerance: 0.0,
        compute: |i| {
            i.profile
                .iter()
                .filter(|d| d.below_twenty_mill_floor() && d.never_voted_twenty_mills())
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/districts-just-below-the-floor-unexplained",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts that voted well above twenty mills and still report a Class I rate just \
                under it — the anomaly the corpus's model of the floor does not explain",
        pinned: 14.0,
        tolerance: 0.0,
        compute: |i| {
            i.profile
                .iter()
                .filter(|d| d.below_twenty_mill_floor() && !d.never_voted_twenty_mills())
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/median-effective-class1-millage",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The statewide median effective Class I operating rate, in mills, TY2023",
        pinned: 23.40,
        tolerance: 0.005,
        compute: |i| profile_median(i, |d| d.effective_class1_millage),
    },
    Figure {
        key: "dispersion/median-voted-operating-millage",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The statewide median voted current operating rate, in mills, TY2023",
        pinned: 42.31,
        tolerance: 0.005,
        compute: |i| profile_median(i, |d| d.current_operating_millage),
    },
    Figure {
        key: "dispersion/maximum-effective-class1-millage",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The highest effective Class I operating rate in the state, in mills, TY2023",
        pinned: 84.29,
        tolerance: 0.005,
        compute: |i| {
            dispersion::profile::column(&i.profile, |d| d.effective_class1_millage)
                .into_iter()
                .fold(f64::MIN, f64::max)
        },
    },
    Figure {
        key: "dispersion/median-millage-reduction",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "How much of its voted millage the median district has lost to H.B. 920 reduction \
                factors — the median of the per-district ratio",
        pinned: 0.4245,
        tolerance: 0.0001,
        compute: |i| {
            let r = millage_reductions(i);
            r[r.len() / 2]
        },
    },
    Figure {
        key: "dispersion/largest-millage-reduction",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The largest reduction in the state, as a share of voted millage",
        pinned: 0.7467,
        tolerance: 0.0001,
        compute: |i| {
            *millage_reductions(i)
                .last()
                .expect("districts report a reduction")
        },
    },
    Figure {
        key: "dispersion/sd1-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts in one tax year of Table SD-1 — a different population from the \
                profile report's 606 and from the funding model's 609",
        pinned: 611.0,
        tolerance: 0.0,
        compute: |i| i.sd1.iter().filter(|r| r.tax_year == 2024).count() as f64,
    },
    Figure {
        key: "dispersion/districts-at-twenty-mills-on-class-one-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts at exactly twenty mills on the Class I rate, TY2024 Table SD-1",
        pinned: 155.0,
        tolerance: 0.0,
        compute: |i| sd1_at_twenty(i, 2024, |r| r.class1_rate) as f64,
    },
    // `parameter/twenty-mill-floor`. R.C. 319.301(E)(2) measures the floor on a district's own
    // current-expense taxes *combined with* the pre-1982 joint vocational taxes, and the corpus's
    // model carries only the first term. Read backwards from the fourteen districts sitting just
    // under the floor, the omitted term implies 1981 joint vocational rates a hair above the two
    // mills the same section names — which is what says the term is not the wrong size.
    Figure {
        key: "dispersion/implied-1981-joint-vocational-rate-low",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The smallest TY1981 joint vocational current-expense rate, in mills, implied by \
                a district sitting under the twenty-mill floor having voted past it",
        pinned: 2.006,
        tolerance: 0.0005,
        compute: |i| implied_1981_rates(i).0,
    },
    Figure {
        key: "dispersion/implied-1981-joint-vocational-rate-high",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The largest of the same \u{2014} Bradford Exempted Village, the district a \
                rounding account of the shortfalls cannot reach",
        pinned: 2.278,
        tolerance: 0.0005,
        compute: |i| implied_1981_rates(i).1,
    },
    // And the term the two figures above size is disconfirmed. It belongs to the joint vocational
    // district rather than to the member, so it binds every member alike; these are the counts and
    // rates that show it does not.
    // Ohio's joint vocational sector, which nothing here could find until the directory's agency
    // type was read for what it actually holds.
    // The relief cliff, read against the fund the five-year forecasts report. The first two are
    // the control: the grant never passed through the general fund, which is what makes the
    // absence of a signal after it ended mean something.
    Figure {
        key: "project/relief-federal-revenue-fy2019",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Federal revenue to the 607 districts the relief join reaches, FY2019 \u{2014} the \
                last year before the pandemic grants",
        pinned: 1_579_183_000.0,
        tolerance: 1.0,
        compute: |_| relief_aggregate(project::esser::BASELINE_YEAR, |y| y.federal_revenue),
    },
    Figure {
        key: "project/relief-federal-revenue-at-the-peak",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same at the FY2022 peak \u{2014} a rise of 139% in three years",
        pinned: 3_775_608_000.0,
        tolerance: 1.0,
        compute: |_| relief_aggregate(2022, |y| y.federal_revenue),
    },
    Figure {
        key: "project/general-fund-revenue-at-the-relief-peak",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Their general fund revenue in the same year \u{2014} below what it was in FY2020, \
                which is how the relief money is known never to have entered it",
        pinned: 20_564_598_850.0,
        tolerance: 1.0,
        compute: |_| relief_aggregate(2022, |y| y.general_fund_revenue),
    },
    Figure {
        key: "project/relief-exposure-against-later-spending",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Correlation between a district's relief per pupil and its general fund spending \
                growth after the cliff \u{2014} the recurring-cost reading's prediction, tested",
        pinned: 0.0274,
        tolerance: 0.000_05,
        compute: |_| project::esser::exposure_against_spending_growth(),
    },
    Figure {
        key: "project/relief-cliff-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the Census panel and the five-year forecasts both reach in every year \
                the comparison needs",
        pinned: 607.0,
        tolerance: 0.0,
        compute: |_| project::esser::districts().len() as f64,
    },
    Figure {
        key: "project/districts-spending-less-after-the-cliff",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of those, the ones spending less from the general fund in FY2025 than FY2023 \
                \u{2014} spread across every exposure quartile, not concentrated in the exposed one",
        pinned: 27.0,
        tolerance: 0.0,
        compute: |_| {
            project::esser::districts()
                .iter()
                .filter(|d| d.spending_growth < 0.0)
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/regional-service-agencies",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Ohio agencies the federal directory types as regional education service agencies \
                \u{2014} joint vocational districts and educational service centers together",
        pinned: 100.0,
        tolerance: 0.0,
        compute: |_| dispersion::lea_directory::service_agencies().len() as f64,
    },
    Figure {
        key: "dispersion/joint-vocational-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Of those, the joint vocational school districts \u{2014} the same 49 whether they \
                are picked out by name or by whether they levy property tax",
        pinned: 49.0,
        tolerance: 0.0,
        compute: |_| dispersion::lea_directory::joint_vocational_districts().len() as f64,
    },
    Figure {
        key: "dispersion/joint-vocational-rows-outside-the-comparable-set",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Joint vocational rows in the F-33 Ohio panel, every one of them marked outside \
                the comparable set \u{2014} the peer-grouping question, already answered",
        pinned: 121.0,
        tolerance: 0.0,
        compute: |_| joint_vocational_panel_rows() as f64,
    },
    Figure {
        key: "dispersion/eastland-fairfield-enrolment-fy2023",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Eastland-Fairfield's enrollment on the Census count, FY2023 \u{2014} a head count \
                and not a full-time equivalent, which is what makes a ratio off it a trap",
        pinned: 1_160.0,
        tolerance: 0.0,
        compute: |_| eastland_fairfield(2023).map_or(f64::NAN, |row| row.enrollment),
    },
    Figure {
        key: "dispersion/eastland-fairfield-spending-per-pupil-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Its current spending over that count, FY2024 \u{2014} the double count the node's \
                own description warns about, in one number",
        pinned: 20_869.0,
        tolerance: 1.0,
        compute: |_| {
            eastland_fairfield(2024)
                .and_then(|row| Some(row.current_spending? / row.enrollment))
                .unwrap_or(f64::NAN)
        },
    },
    Figure {
        key: "dispersion/comparable-median-spending-per-pupil-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The median of the comparable districts it is set against, FY2024",
        pinned: 15_426.0,
        tolerance: 1.0,
        compute: |_| comparable_median_spending_per_pupil(2024),
    },
    Figure {
        key: "project/eastland-fairfield-property-tax-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Eastland-Fairfield's property tax in FY2025, the last closed year of the \
                Auditor's finances \u{2014} the funding series the node recorded as unpopulated",
        pinned: 25_891_768.0,
        tolerance: 1.0,
        compute: |_| eastland_fairfield_finances(|y| y.property_tax),
    },
    Figure {
        key: "project/eastland-fairfield-state-aid-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Its unrestricted state aid in the same year, which more than doubled over the six \
                while the levy rose by three fifths",
        pinned: 12_088_067.0,
        tolerance: 1.0,
        compute: |_| eastland_fairfield_finances(|y| y.unrestricted_aid),
    },
    Figure {
        key: "project/joint-vocational-districts-named-for-one-county",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Joint vocational districts whose own name contains exactly one Ohio county, which \
                is the only candidate roster a name gives you",
        pinned: 24.0,
        tolerance: 0.0,
        compute: |_| project::joint_vocational::county_named().len() as f64,
    },
    Figure {
        key: "project/joint-vocational-rosters-reconciling-with-their-county",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of those, the ones whose levies reconcile against the district's own books \
                \u{2014} the county is their whole membership and for the other twelve it is not",
        pinned: 12.0,
        tolerance: 0.0,
        compute: |_| project::joint_vocational::reconciling().len() as f64,
    },
    Figure {
        key: "project/eastland-fairfield-statutory-members",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts on Eastland-Fairfield\u{2019}s planning-district roster that carry its levy \
                \u{2014} the members by statute, against one more by contract",
        pinned: 15.0,
        tolerance: 0.0,
        compute: |_| eastland_fairfield_levying_members() as f64,
    },
    Figure {
        key: "dispersion/districts-in-a-joint-vocational-district",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts carrying a joint vocational operating levy in Table SD-1, TY2024 \u{2014} \
                the membership the abstract never names and the column pair settles",
        pinned: 501.0,
        tolerance: 0.0,
        compute: |i| joint_vocational_membership(i, 2024).0 as f64,
    },
    Figure {
        key: "dispersion/districts-in-no-joint-vocational-district",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts carrying none, TY2024 \u{2014} for which R.C. 319.301(E)(1) has no \
                referent at all",
        pinned: 110.0,
        tolerance: 0.0,
        compute: |i| joint_vocational_membership(i, 2024).1 as f64,
    },
    Figure {
        key: "dispersion/shelby-joint-vocational-class1-mills",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The Class I rate, in mills, that Shelby County's eight districts jointly fit in \
                TY2024 \u{2014} two numbers explaining eight levies, which is co-membership",
        pinned: 2.672_22,
        tolerance: 0.000_005,
        compute: |i| {
            county_joint_vocational_fit(i, "Shelby", 2024).map_or(f64::NAN, |fit| fit.class1_mills)
        },
    },
    Figure {
        key: "dispersion/shelby-joint-vocational-class2-mills",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "The Class II rate of the same fit, in mills \u{2014} both far enough above the \
                two-mill floor that the fit is not the trivial one",
        pinned: 4.693_03,
        tolerance: 0.000_005,
        compute: |i| {
            county_joint_vocational_fit(i, "Shelby", 2024).map_or(f64::NAN, |fit| fit.class2_mills)
        },
    },
    Figure {
        key: "dispersion/botkins-floor-shortfall-mills",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How far Botkins Local sits below the twenty-mill floor, TY2024 \u{2014} in the \
                same joint vocational district as Anna Local, which sits on it",
        pinned: 0.0705,
        tolerance: 0.000_05,
        compute: |i| floor_shortfall(i, "049767", 2024),
    },
    Figure {
        key: "dispersion/mccomb-floor-shortfall-mills",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How far McComb Local sits below it \u{2014} the second largest shortfall of the \
                fourteen, in a district that is part of no joint vocational district",
        pinned: 0.1076,
        tolerance: 0.000_05,
        compute: |i| floor_shortfall(i, "047456", 2024),
    },
    Figure {
        key: "dispersion/districts-below-the-floor-in-every-tax-year",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts below the twenty-mill floor on the computed Class I rate in all four \
                tax years \u{2014} a shortfall that survives four annual recomputations is not a \
                rounding residual",
        pinned: 17.0,
        tolerance: 0.0,
        compute: |i| below_the_floor_in_every_tax_year(i) as f64,
    },
    Figure {
        key: "dispersion/districts-at-twenty-mills-on-the-combined-base-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts at exactly twenty mills on the value-weighted real property rate, \
                TY2024 — the combined-base hypothesis, disconfirmed",
        pinned: 62.0,
        tolerance: 0.0,
        compute: |i| sd1_at_twenty(i, 2024, |r| r.real_property_millage) as f64,
    },
    // `formula-component/fsfp-enrolment-supplements`, `fsfp-performance-supplement` and
    // `fsfp-gifted-units`. All three compute through `project::panel`'s public API and always
    // did — what was missing was the binding, which is what #158 is about rather than #157.
    Figure {
        key: "project/base-funding-supplement-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The base funding supplement statewide — $40 a pupil, every district, no test",
        pinned: 56_079_575.0,
        tolerance: 1.0,
        compute: |i| i.panel.iter().map(|r| r.supplements.base_funding).sum(),
    },
    Figure {
        key: "project/base-funding-supplement-per-district",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same, per district",
        pinned: 92_084.69,
        tolerance: 0.01,
        compute: |i| {
            i.panel
                .iter()
                .map(|r| r.supplements.base_funding)
                .sum::<f64>()
                / i.panel.len() as f64
        },
    },
    Figure {
        key: "project/enrolment-growth-supplement-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The enrollment growth supplement statewide — $250 a pupil on the whole roll, for \
                a district whose enrollment rose 3% over three years",
        pinned: 39_379_553.0,
        tolerance: 1.0,
        compute: |i| i.panel.iter().map(|r| r.supplements.growth).sum(),
    },
    Figure {
        key: "project/enrolment-growth-supplement-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts that cleared the three-per-cent cliff",
        pinned: 43.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| r.supplements.growth_eligible)
                .count() as f64
        },
    },
    Figure {
        key: "project/enrolment-growth-supplement-per-district",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same, per district that draws it — the comparison that makes the two \
                supplements different in kind rather than in size",
        pinned: 915_803.56,
        tolerance: 0.01,
        compute: |i| {
            let total: f64 = i.panel.iter().map(|r| r.supplements.growth).sum();
            let n = i
                .panel
                .iter()
                .filter(|r| r.supplements.growth_eligible)
                .count();
            total / n as f64
        },
    },
    Figure {
        // A magnitude, with the direction in the key: Ohio's median district is shrinking.
        key: "project/median-three-year-enrolment-decline",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far the median district's enrollment fell over the three years the growth \
                supplement measures",
        pinned: 0.048417,
        tolerance: 0.00001,
        compute: |i| {
            let mut changes: Vec<f64> = i
                .panel
                .iter()
                .map(|r| r.supplements.enrollment_change)
                .collect();
            changes.sort_by(f64::total_cmp);
            -changes[changes.len() / 2]
        },
    },
    Figure {
        key: "project/largest-forgone-growth-supplement",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What three hundredths of a percentage point cost the district that came closest \
                to the cliff and missed",
        pinned: 430_476.80,
        tolerance: 0.01,
        compute: |i| {
            just_below_the_growth_cliff(i)
                .first()
                .map_or(0.0, |(_, _, forgone)| *forgone)
        },
    },
    Figure {
        // *Besides* the nearest miss, which the node names and prices separately. Four districts
        // sit in the band; the sentence is about the other three, and a figure of four bound to
        // "three other districts" would be the check passing on a definition nobody stated.
        key: "project/other-districts-just-below-the-growth-cliff",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts between 2.7% and 3% enrollment growth besides the nearest miss — near \
                the cliff, and paid nothing for it",
        pinned: 3.0,
        tolerance: 0.0,
        compute: |i| just_below_the_growth_cliff(i).len().saturating_sub(1) as f64,
    },
    Figure {
        key: "project/performance-supplement-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The performance supplement statewide",
        pinned: 55_676_980.0,
        tolerance: 1.0,
        compute: |i| i.panel.iter().map(|r| r.performance.amount).sum(),
    },
    // `intervention/academic-distress-commission` and the performance supplement's own node.
    // The supplement reaches districts the same report card put under state control,
    // which is checkable only because the FY2027 model carries the ratings and the payment on one
    // row. Bound in both nodes that state it.
    Figure {
        key: "project/performance-supplement-to-youngstown",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the FY2027 model pays the one district still under an academic distress \
                commission",
        pinned: 162_207.67,
        tolerance: 0.01,
        compute: |i| {
            i.panel
                .iter()
                .find(|r| r.irn == "045161")
                .map_or(0.0, |r| r.performance.amount)
        },
    },
    Figure {
        key: "project/districts-below-the-release-threshold",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts rated below the three stars R.C. 3302.10(N)(1) requires to begin a \
                transition out of an academic distress commission",
        pinned: 59.0,
        tolerance: 0.0,
        compute: |i| below_the_release_threshold(i).0 as f64,
    },
    Figure {
        key: "project/districts-below-the-release-threshold-paid",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of those are paid a performance supplement anyway \u{2014} none of them \
                through the star route",
        pinned: 15.0,
        tolerance: 0.0,
        compute: |i| below_the_release_threshold(i).1 as f64,
    },
    Figure {
        key: "project/performance-supplement-below-the-release-threshold",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What those districts receive between them",
        pinned: 3_036_977.90,
        tolerance: 0.01,
        compute: |i| below_the_release_threshold(i).2,
    },
    Figure {
        key: "project/performance-supplement-least-poor-quintile",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Mean performance supplement per pupil in the least-poor quintile",
        pinned: 55.92,
        tolerance: 0.005,
        compute: |i| performance_quintiles(i)[0].0,
    },
    Figure {
        key: "project/performance-supplement-second-quintile",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same, second quintile",
        pinned: 43.51,
        tolerance: 0.005,
        compute: |i| performance_quintiles(i)[1].0,
    },
    Figure {
        key: "project/performance-supplement-third-quintile",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same, third quintile",
        pinned: 35.62,
        tolerance: 0.005,
        compute: |i| performance_quintiles(i)[2].0,
    },
    Figure {
        key: "project/performance-supplement-fourth-quintile",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same, fourth quintile",
        pinned: 30.62,
        tolerance: 0.005,
        compute: |i| performance_quintiles(i)[3].0,
    },
    Figure {
        key: "project/performance-supplement-poorest-quintile",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same, poorest quintile — the other end of a gradient that runs against need",
        pinned: 21.84,
        tolerance: 0.005,
        compute: |i| performance_quintiles(i)[4].0,
    },
    Figure {
        key: "project/performance-supplement-gradient",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How many times more per pupil the least-poor quintile receives than the poorest",
        pinned: 2.5605,
        tolerance: 0.0005,
        compute: |i| {
            let q = performance_quintiles(i);
            q[0].0 / q[4].0
        },
    },
    Figure {
        key: "project/performance-supplement-qualifying-least-poor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Share of the least-poor quintile that qualifies for the supplement at all",
        pinned: 0.9421,
        tolerance: 0.0001,
        compute: |i| performance_quintiles(i)[0].1,
    },
    Figure {
        key: "project/performance-supplement-qualifying-poorest",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The same for the poorest quintile",
        pinned: 0.4720,
        tolerance: 0.0001,
        compute: |i| performance_quintiles(i)[4].1,
    },
    Figure {
        key: "project/gifted-identification-falls-with-poverty",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How strongly the share of pupils a district identifies as gifted falls as its \
                disadvantaged share rises — the magnitude of a negative correlation",
        pinned: 0.6726,
        tolerance: 0.0005,
        compute: |i| {
            let (x, y): (Vec<f64>, Vec<f64>) = sizeable(i)
                .iter()
                .map(|r| (r.dpia.percentage, identified_share(r)))
                .unzip();
            dispersion::wealth_neutrality(&x, &y)
                .expect("a paired series")
                .correlation
                .abs()
        },
    },
    Figure {
        key: "project/gifted-identification-rises-with-property-wealth",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same against valuation per pupil — real, monotone, and half the strength of \
                the poverty gradient",
        pinned: 0.3483,
        tolerance: 0.0005,
        compute: |i| {
            let (x, y): (Vec<f64>, Vec<f64>) = sizeable(i)
                .iter()
                .filter_map(|r| Some((r.valuation_per_pupil?, identified_share(r))))
                .unzip();
            dispersion::wealth_neutrality(&x, &y)
                .expect("a paired series")
                .correlation
        },
    },
    // `formula-component/fsfp-disadvantaged-pupil-impact-aid`. The two counts DPIA blends, summed
    // over the panel, because the node's claim about their *vintages* rests on their sizes: the
    // greenbook publishes both statewide for FY2025, the term the workbook labels FY25 lands on
    // its figure and the term it labels FY26 lands 15% away from it. See #174.
    //
    // Rounded to a whole pupil inside `compute`. An ADM is a full-time equivalent and sums to a
    // fraction; a `Count` is compared exactly, and the corpus quotes these as pupils.
    Figure {
        key: "project/dpia-economically-disadvantaged-adm-statewide",
        owner: "crates/project",
        unit: Unit::Count,
        label: "`d1a` summed over the panel — the FY2025 economically disadvantaged ADM the \
                FY2027 model is still funding on",
        pinned: 856_236.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .map(|r| r.dpia.economically_disadvantaged_adm)
                .sum::<f64>()
                .round()
        },
    },
    Figure {
        key: "project/dpia-directly-certified-adm-statewide",
        owner: "crates/project",
        unit: Unit::Count,
        label: "`d1b` summed over the panel — the directly certified ADM, which the workbook \
                heads FY26 and the act would have on FY2027",
        pinned: 474_197.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .map(|r| r.dpia.directly_certified_adm)
                .sum::<f64>()
                .round()
        },
    },
    // `formula-component/temporary-transitional-aid-guarantee`. The finding is a negative and the
    // pair of figures is the whole of it: guarantee status looks like it predicts achievement and
    // stops doing so the moment poverty is held constant.
    Figure {
        key: "project/guarantee-predicts-achievement-raw",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How strongly being on the guarantee predicts a district's Performance Index, \
                before any control",
        pinned: 0.18686,
        tolerance: 0.0005,
        compute: |i| {
            let (guarantee, index, _) = guarantee_against_achievement(i);
            dispersion::wealth_neutrality(&guarantee, &index)
                .expect("a paired series")
                .correlation
        },
    },
    Figure {
        key: "project/guarantee-predicts-achievement-holding-poverty",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same, holding economic disadvantage constant — what is left of it, which is \
                nothing",
        pinned: 0.03457,
        tolerance: 0.0005,
        compute: |i| {
            let (guarantee, index, poverty) = guarantee_against_achievement(i);
            let pair = |x: &[f64], y: &[f64]| {
                dispersion::wealth_neutrality(x, y)
                    .expect("a paired series")
                    .correlation
            };
            dispersion::partial_correlation(
                pair(&guarantee, &index),
                pair(&guarantee, &poverty),
                pair(&index, &poverty),
            )
            .expect("a defined partial")
        },
    },
    Figure {
        key: "project/median-performance-index-on-the-guarantee",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Median Performance Index among districts the guarantee holds up",
        // 89.85 and not the 89.9 two places carried: `median_interpolated` averages the two
        // middle observations of an even series and the figure was taken as the upper of them,
        // which is the same local-median defect #494 finished correcting across the workspace.
        pinned: 89.85,
        tolerance: 0.005,
        compute: |i| median_index(i, true),
    },
    Figure {
        key: "project/median-performance-index-on-the-formula",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Median Performance Index among districts the formula funds — the raw gap the \
                control above dissolves",
        pinned: 85.6,
        tolerance: 0.005,
        compute: |i| median_index(i, false),
    },
    Figure {
        key: "project/model-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts in the department's FY2027 funding model",
        pinned: 609.0,
        tolerance: 0.0,
        compute: |i| i.panel.len() as f64,
    },
    Figure {
        key: "project/districts-at-the-minimum-state-share",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose state share is the 10% floor rather than the computed share",
        pinned: 138.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| r.at_minimum_state_share())
                .count() as f64
        },
    },
    // The mechanism's incidence and its cost, which are different figures and were one.
    Figure {
        key: "project/open-enrolment-clawback-carrying",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts charged an open-enrollment adjustment, FY2027",
        pinned: 43.0,
        tolerance: 0.0,
        compute: |i| clawback(&i.panel).charged as f64,
    },
    Figure {
        key: "project/open-enrolment-clawback-adjustment",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Total open-enrollment adjustment charged, FY2027 — gross of the guarantee it meets",
        pinned: 5_110_050.0,
        tolerance: 0.5,
        compute: |i| clawback(&i.panel).adjustment,
    },
    Figure {
        key: "project/open-enrolment-clawback-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose guarantee is reduced by the open-enrollment clawback, FY2027",
        pinned: 22.0,
        tolerance: 0.0,
        compute: |i| clawback(&i.panel).reduced as f64,
    },
    Figure {
        key: "project/open-enrolment-clawback-withheld",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Total withheld by the open-enrollment clawback, FY2027",
        pinned: 3_037_537.0,
        tolerance: 0.5,
        compute: |i| clawback(&i.panel).withheld,
    },
    Figure {
        key: "project/open-enrolment-clawback-largest",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The largest single open-enrollment clawback, FY2027 — Columbus City",
        pinned: 674_561.0,
        tolerance: 0.5,
        compute: |i| clawback(&i.panel).largest,
    },
    Figure {
        key: "project/open-enrolment-clawback-second-largest",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The second largest open-enrollment clawback, FY2027 — Cuyahoga Falls",
        pinned: 640_025.0,
        tolerance: 0.5,
        compute: |i| clawback(&i.panel).second,
    },
    Figure {
        key: "project/statewide-average-base-cost-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "FY2027 statewide average base cost per pupil, the rate the clawback is charged at",
        pinned: 8_241.61,
        tolerance: 0.005,
        compute: |_| project::panel::AVERAGE_BASE_COST_PER_PUPIL,
    },
    Figure {
        key: "project/targeted-assistance-median-weighted-wealth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "FY2027 statewide median weighted wealth, the targeted assistance capacity median",
        pinned: 392_151_306.63,
        tolerance: 0.005,
        compute: |_| project::panel::TA_MEDIAN_WEIGHTED_WEALTH,
    },
    Figure {
        key: "project/targeted-assistance-median-wealth-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "FY2027 statewide median weighted wealth per pupil, the wealth-tier median",
        pinned: 276_708.97,
        tolerance: 0.005,
        compute: |_| project::panel::TA_MEDIAN_WEALTH_PER_PUPIL,
    },
    Figure {
        key: "project/targeted-assistance-statewide-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "FY2027 targeted assistance, summed over the panel",
        pinned: 1_364_333_154.32,
        tolerance: 0.005,
        compute: |i| {
            i.panel
                .iter()
                .map(|r| r.categoricals.targeted_assistance)
                .sum()
        },
    },
    Figure {
        key: "project/targeted-assistance-wealth-millage",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The wealth tier's rate against the median district, as LSC states it: 14 mills",
        pinned: 14.0,
        tolerance: 0.0005,
        compute: |_| {
            mills_before(
                &plan_targeted_assistance(),
                "and the district\u{2019}s weighted wealth per pupil multiplied by 11.2 mills",
            )
        },
    },
    Figure {
        key: "project/targeted-assistance-district-millage",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The wealth tier's rate against the district's own wealth: 11.2 mills",
        pinned: 11.2,
        tolerance: 0.0005,
        compute: |_| {
            mills_before(
                &plan_targeted_assistance(),
                "This calculation is summarized below. Before any guarantees or phase-ins, the \
                 wealth amount",
            )
        },
    },
    Figure {
        key: "project/targeted-assistance-capacity-millage",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The capacity tier's rate against the gap to median weighted wealth: 8 mills",
        pinned: 8.0,
        tolerance: 0.0005,
        compute: |_| {
            mills_before(
                &plan_targeted_assistance(),
                "multiplied by the difference between the statewide median district\u{2019}s \
                 weighted wealth and the district\u{2019}s weighted wealth",
            )
        },
    },
    Figure {
        key: "project/first-targeted-assistance-millage",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The target millage of the FY2014 targeted assistance this one replaced: 6 mills",
        pinned: 6.0,
        tolerance: 0.0005,
        compute: |_| mills_before(&first_targeted_assistance(), "in each fiscal year. As a result"),
    },
    Figure {
        key: "project/capacity-aid-multiplier-fy2016",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Capacity aid's multiplier in FY2016, the first of the three it had",
        pinned: 2.75,
        tolerance: 0.0005,
        compute: |_| amount_after(&capacity_aid("hb64"), "Capacity aid multiplier = "),
    },
    Figure {
        key: "project/capacity-aid-multiplier-fy2017",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Capacity aid's multiplier in FY2017",
        pinned: 3.5,
        tolerance: 0.0005,
        compute: |_| {
            amount_after(
                &capacity_aid("hb49"),
                "computing capacity aid funds from ",
            )
        },
    },
    Figure {
        key: "project/capacity-aid-multiplier-fy2018",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Capacity aid's multiplier in FY2018 and FY2019, the last of the three",
        pinned: 4.0,
        tolerance: 0.0005,
        compute: |_| {
            amount_after(
                &capacity_aid("hb49"),
                "capacity aid funds from 3.5 in FY 2017 to ",
            )
        },
    },
    Figure {
        key: "project/targeted-assistance-fy2022-estimate",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Targeted assistance in FY2022 as LSC estimated it, before guarantees or phase-ins",
        pinned: 988_400_000.0,
        tolerance: 0.005,
        compute: |_| {
            amount_after(
                &plan_targeted_assistance(),
                "targeted assistance is estimated to be ",
            ) * 1_000_000.0
        },
    },
    Figure {
        key: "project/targeted-assistance-growth-since-the-plan",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The growth in targeted assistance from FY2022 to FY2027, with no rate changed",
        pinned: 0.380_345_158_154_592_9,
        tolerance: 0.000_005,
        compute: |i| {
            let fy2027: f64 = i
                .panel
                .iter()
                .map(|r| r.categoricals.targeted_assistance)
                .sum();
            let fy2022 = amount_after(
                &plan_targeted_assistance(),
                "targeted assistance is estimated to be ",
            ) * 1_000_000.0;
            fy2027 / fy2022 - 1.0
        },
    },
    Figure {
        key: "project/special-education-weight-rescaling",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "What the plan multiplied the 2009 special education weights by, all six alike",
        pinned: 0.837_925_779_893_096_6,
        tolerance: 0.000_005,
        compute: |_| {
            let then = evidence_based_weights();
            project::panel::SPECIAL_EDUCATION_WEIGHTS
                .iter()
                .zip(then)
                .map(|(now, was)| now / was)
                .sum::<f64>()
                / 6.0
        },
    },
    Figure {
        key: "project/special-education-raise-at-the-plan",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What the plan raised every special education category by, over the FY2017 amounts",
        pinned: 0.111_183_608_345_807_1,
        tolerance: 0.000_005,
        compute: |_| {
            let base = base_cost_fy2022();
            let before = implied_divisor(
                &special_education_amounts_fy2017(),
                &evidence_based_weights(),
            );
            let rescaling = {
                let then = evidence_based_weights();
                project::panel::SPECIAL_EDUCATION_WEIGHTS
                    .iter()
                    .zip(then)
                    .map(|(now, was)| now / was)
                    .sum::<f64>()
                    / 6.0
            };
            rescaling * base / before - 1.0
        },
    },
    Figure {
        key: "project/english-learner-amount-carried-into-the-plan",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2015 English learner category 1 amount the plan's first weight re-expresses",
        pinned: 1_515.0,
        tolerance: 0.005,
        compute: |_| {
            dollars_after(
                &project::greenbook::greenbook("hb59").flat(),
                "1 LEP students in U.S. schools for no more than 180 days and not",
                2,
            )[1]
        },
    },
    Figure {
        key: "project/career-technical-base-cost-implied-fy2022",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2022 career-technical base cost the plan's six weights imply, never stated",
        pinned: 8_333.115_691_651_989,
        tolerance: 0.005,
        compute: |_| {
            let weights: Vec<f64> = project::panel::CTE_WEIGHTS
                .iter()
                .copied()
                .chain(std::iter::once(project::panel::CTE_ASSOCIATED_WEIGHT))
                .collect();
            implied_divisor(&career_technical_amounts_fy2017(), &weights)
        },
    },
    Figure {
        key: "project/growth-supplement-appropriation-fy2021",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "ALI 200636 in FY2021, the last year the enrollment growth supplement was paid",
        pinned: 23_000_000.0,
        tolerance: 0.005,
        compute: |_| enacted_line("200636", 2021),
    },
    Figure {
        key: "project/growth-supplement-appropriation-fy2022",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "ALI 200636 in FY2022, when the plan cut the supplement to nothing",
        pinned: 0.0,
        tolerance: 0.005,
        compute: |_| enacted_line("200636", 2022),
    },
    Figure {
        key: "project/base-funding-supplements-fy2006",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The four FY2006 base funding supplements summed, which is the amount paid flat now",
        pinned: 40.0,
        tolerance: 0.005,
        compute: |_| base_funding_supplements_fy2006(),
    },
    Figure {
        key: "project/outcome-bonus-share-of-the-formula-amount",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What the FY2016-19 graduation and reading bonuses paid, as a share of base cost",
        pinned: 0.075,
        tolerance: 0.000_005,
        compute: |_| {
            let lsc = project::greenbook::greenbook("hb64").flat();
            assert!(lsc.contains(
                "Graduation bonus = Graduation rate x 0.075 x Formula amount x Graduate count x \
                 State share index"
            ));
            0.075
        },
    },
    Figure {
        key: "dispersion/panel-real-per-pupil-growth-fy2010-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Real spending per pupil on the comparable district panel, FY2010 to FY2024",
        pinned: 0.088_586_501_832_213_17,
        tolerance: 0.000_005,
        compute: |_| {
            let series = dispersion::ohio_panel::spending_by_year();
            series[&2024].real_per_pupil / series[&2010].real_per_pupil - 1.0
        },
    },
    Figure {
        key: "dispersion/panel-real-total-fy2024-over-fy2010",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Real total spending on the same panel in FY2024 as a multiple of FY2010's",
        pinned: 0.988_911_040_817_362_5,
        tolerance: 0.000_005,
        compute: |_| {
            let series = dispersion::ohio_panel::spending_by_year();
            series[&2024].real_total / series[&2010].real_total
        },
    },
    Figure {
        key: "dispersion/panel-enrolment-decline-fy2010-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Fall membership lost on the same panel over the same years, which is the difference",
        pinned: 0.091_564_116_261_855_12,
        tolerance: 0.000_005,
        compute: |_| {
            let series = dispersion::ohio_panel::spending_by_year();
            1.0 - series[&2024].enrollment / series[&2010].enrollment
        },
    },
    Figure {
        key: "dispersion/panel-real-total-fall-fy2020-fy2021",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The pandemic year's fall in real total district spending, which per pupil hides",
        pinned: 0.033_342_033_569_011_8,
        tolerance: 0.000_005,
        compute: |_| {
            let series = dispersion::ohio_panel::spending_by_year();
            1.0 - series[&2021].real_total / series[&2020].real_total
        },
    },
    Figure {
        key: "dispersion/panel-pupils-lost-fy2021",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Fall membership the comparable panel lost in one year, FY2020 to FY2021",
        pinned: 54_777.0,
        tolerance: 0.0,
        compute: |_| {
            let series = dispersion::ohio_panel::spending_by_year();
            series[&2020].enrollment - series[&2021].enrollment
        },
    },
    Figure {
        key: "project/parity-aid-millage-fy2002",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Parity aid's millage in FY2002, the first ancestor of targeted assistance",
        pinned: 9.5,
        tolerance: 0.0005,
        compute: |_| {
            mills_before(
                &project::greenbook::greenbook("hb94").flat(),
                "(above the adequacy level) to the 80th percentile",
            )
        },
    },
    Figure {
        key: "project/parity-aid-districts-fy2002",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts eligible for parity aid in FY2002, of about 612",
        pinned: 492.0,
        tolerance: 0.0,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb94").flat(),
                "Overall, about ",
            )
        },
    },
    Figure {
        key: "project/parity-aid-districts-fy2009",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts eligible for parity aid in FY2009, its last year as a district payment",
        pinned: 367.0,
        tolerance: 0.0,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb119").flat(),
                "lowest wealth districts in FY 2008 and the ",
            )
        },
    },
    Figure {
        key: "project/the-threshold-targeted-assistance-inherited",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The 490th lowest district of the era's panel, which is parity aid's own threshold",
        pinned: 0.800_653_594_771_241_9,
        tolerance: 0.000_005,
        compute: |_| {
            let districts = dispersion::ohio_panel::spending_by_year()[&2013].districts;
            490.0 / districts as f64
        },
    },
    Figure {
        key: "project/transportation-proration-earmark-fy2014",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The earmark the transportation proration divides by, FY2014",
        pinned: 413_385_915.0,
        tolerance: 0.005,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb59").flat(),
                "Prorated Transportation Aid $ ",
            )
        },
    },
    Figure {
        key: "project/transportation-supplement-earmark-fy2014",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The earmark for the payment that undoes the proration, FY2014",
        pinned: 25_300_000.0,
        tolerance: 0.005,
        compute: |_| {
            amount_after(
                &project::greenbook::greenbook("hb59").flat(),
                "Supplemental Transportation Aid $ ",
            )
        },
    },
    Figure {
        key: "project/transportation-proration-share-of-the-line",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How much of ALI 200502 the proration's own denominator is, FY2014",
        pinned: 0.818_564_044_127_079_4,
        tolerance: 0.000_005,
        compute: |_| {
            let earmark = amount_after(
                &project::greenbook::greenbook("hb59").flat(),
                "Prorated Transportation Aid $ ",
            );
            let line = project::ledger::appropriations::lines()
                .into_iter()
                .find(|l| l.line_item == "200502" && l.fiscal_year == 2014 && l.kind == "enacted")
                .expect("the ledger carries FY2014 pupil transportation")
                .amount;
            earmark / line
        },
    },
    Figure {
        key: "project/sped-transportation-implied-allocation",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The statewide special education transportation allocation FY2027\u{2019}s \
                proration factor implies \u{2014} the enacted earmark divided by the factor the \
                calculator states",
        pinned: 212_348_136.16,
        tolerance: 0.01,
        compute: |_| {
            project::transport::special_education(2027)
                .expect("FY2027 is modelled")
                .implied_statewide()
        },
    },
    Figure {
        key: "project/sped-transportation-districts-allocation",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the 611 districts in the FY2027 calculator are allocated before proration \
                \u{2014} the part of that denominator the model can see",
        pinned: 199_061_038.65,
        tolerance: 0.01,
        compute: |_| {
            project::transport::special_education(2027)
                .expect("FY2027 is modelled")
                .districts
        },
    },
    Figure {
        key: "project/sped-transportation-outside-the-model",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The part of the FY2027 denominator no district in the calculator accounts for, \
                which the greenbook attributes to county DD boards and ESCs",
        pinned: 13_287_097.51,
        tolerance: 0.01,
        compute: |_| {
            project::transport::special_education(2027)
                .expect("FY2027 is modelled")
                .outside_the_model()
        },
    },
    Figure {
        key: "project/sped-transportation-outside-the-model-share",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The same residual as a share of the implied statewide allocation",
        pinned: 0.062_571_930_7,
        tolerance: 0.000_005,
        compute: |_| {
            let allocation =
                project::transport::special_education(2027).expect("FY2027 is modelled");
            allocation.outside_the_model() / allocation.implied_statewide()
        },
    },
    Figure {
        key: "project/sped-transportation-districts-only-factor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The FY2027 proration factor a reader would get by dividing the earmark by the \
                districts the calculator holds, against the 0.91746 it states",
        pinned: 0.978_699_133,
        tolerance: 0.000_000_5,
        compute: |_| {
            project::transport::special_education(2027)
                .expect("FY2027 is modelled")
                .districts_only_factor()
        },
    },
    Figure {
        key: "project/sped-transportation-fy2026-ceiling",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What FY2026\u{2019}s factor of 1.0 leaves for everything outside the calculator \
                \u{2014} the earmark less what its districts are allocated",
        pinned: 11_778_159.68,
        tolerance: 0.01,
        compute: |_| {
            project::transport::special_education(2026)
                .expect("FY2026 is modelled")
                .headroom()
        },
    },
    Figure {
        key: "project/sped-transportation-cost-step",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the prior year\u{2019}s reported costs add to the special education \
                transportation allocation between FY2026 and FY2027",
        pinned: 26_808_906.80,
        tolerance: 0.01,
        compute: |_| {
            project::transport::movement()
                .expect("both years are modelled")
                .cost()
        },
    },
    Figure {
        key: "project/sped-transportation-state-share-fall",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What falling state share percentages take back off that allocation over the same \
                interval \u{2014} the one term of the three that moves against the proration",
        pinned: 4_207_654.26,
        tolerance: 0.01,
        compute: |_| {
            -project::transport::movement()
                .expect("both years are modelled")
                .state_share()
        },
    },
    Figure {
        key: "project/sped-transportation-floor-step",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the floor under the state share adds by stepping from 45.83% to 50%, the \
                term that puts the allocation past its earmark",
        pinned: 11_340_267.79,
        tolerance: 0.01,
        compute: |_| {
            project::transport::movement()
                .expect("both years are modelled")
                .floor()
        },
    },
    Figure {
        key: "project/sped-transportation-at-the-old-floor",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What would have been left of the FY2027 earmark if the floor had stayed at \
                45.83% \u{2014} against the $4.2m it is short at 50%",
        pinned: 7_100_095.14,
        tolerance: 0.01,
        compute: |inputs| {
            let _ = inputs;
            let allocation =
                project::transport::special_education(2027).expect("FY2027 is modelled");
            let movement = project::transport::movement().expect("both years are modelled");
            allocation.appropriation - movement.after_state_share
        },
    },
    Figure {
        key: "project/general-transportation-headroom-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How much of ALI 200502\u{2019}s unearmarked remainder the general transportation \
                formula left unspent in FY2026 \u{2014} the width of a proration factor of 1.0",
        pinned: 5_594_475.23,
        tolerance: 0.01,
        compute: |_| {
            let (paid, line) = project::transport::general_headroom(2026).expect("FY2026");
            line - paid
        },
    },
    Figure {
        key: "project/general-transportation-headroom-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same headroom a year later, on a remainder the legislature raised",
        pinned: 36_760_324.87,
        tolerance: 0.01,
        compute: |_| {
            let (paid, line) = project::transport::general_headroom(2027).expect("FY2027");
            line - paid
        },
    },
    Figure {
        key: "project/sped-transportation-floor-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose FY2027 special education transportation is paid at the statutory \
                floor rather than at their own state share, of the 563 that report a cost",
        pinned: 411.0,
        tolerance: 0.0,
        compute: |_| {
            project::transport::special_education(2027)
                .expect("FY2027 is modelled")
                .at_the_floor as f64
        },
    },
    Figure {
        key: "regime-diff/walter-in-derolph-i",
        owner: "crates/regime-diff",
        unit: Unit::Count,
        label: "Times DeRolph I names Walter, in an opinion that never says overrule",
        pinned: 76.0,
        tolerance: 0.0,
        compute: |_| {
            let opinion = edfund_core::records::record(
                include_str!("../../regime-diff/fixtures/derolph-opinions.txt"),
                "derolph-i",
            );
            let flat = opinion.body.split_whitespace().collect::<Vec<_>>().join(" ");
            assert_eq!(flat.to_lowercase().matches("overrul").count(), 0);
            flat.matches("Walter").count() as f64
        },
    },
    Figure {
        key: "project/gifted-statewide-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "FY2027 gifted funding as the department pays it, summed over the panel",
        pinned: 54_445_264.51,
        tolerance: 0.005,
        // The published column, not `Gifted::total()`. The six parts reconstruct it to 19 cents
        // across 609 districts — the department's own rounding — so this is what it pays and the
        // parts are how it got there. See `gifted-funding-rates.yml`.
        compute: |i| i.panel.iter().map(|r| r.categoricals.gifted).sum(),
    },
    Figure {
        key: "project/gifted-coordinator-aid-statewide",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "FY2027 gifted coordinator units, what they pay statewide",
        pinned: 13_995_587.23,
        tolerance: 0.005,
        compute: |i| i.panel.iter().map(|r| r.gifted.coordinator_aid).sum(),
    },
    Figure {
        key: "project/gifted-specialist-k8-aid-statewide",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "FY2027 gifted K-8 intervention specialist units, what they pay statewide",
        pinned: 20_980_411.17,
        tolerance: 0.005,
        compute: |i| i.panel.iter().map(|r| r.gifted.specialist_k8_aid).sum(),
    },
    Figure {
        key: "project/gifted-specialist-9-12-aid-statewide",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "FY2027 gifted 9-12 intervention specialist units, what they pay statewide",
        pinned: 12_633_770.59,
        tolerance: 0.005,
        compute: |i| i.panel.iter().map(|r| r.gifted.specialist_9_12_aid).sum(),
    },
    // ---- crates/regime-diff ------------------------------------------------------------------
    Figure {
        key: "regime-diff/charge-off-districts-with-a-difference",
        owner: "crates/regime-diff",
        unit: Unit::Count,
        label: "Districts the charge-off counterfactual can value under both regimes",
        pinned: 606.0,
        tolerance: 0.0,
        compute: |i| with_a_total(&i.at_recognized) as f64,
    },
    Figure {
        key: "regime-diff/charge-off-districts-censored",
        owner: "crates/regime-diff",
        unit: Unit::Count,
        label: "Districts whose local capacity the minimum state share censors, so the component \
                row is absent while the total is not",
        pinned: 138.0,
        tolerance: 0.0,
        compute: |i| {
            i.at_recognized
                .iter()
                .filter(|d| d.components[0].successor.is_none())
                .count() as f64
        },
    },
    Figure {
        key: "regime-diff/charge-off-zeroes-base-cost-aid",
        owner: "crates/regime-diff",
        unit: Unit::Count,
        label: "Districts a 23-mill charge-off on recognized valuation would leave with no base \
                cost aid at all",
        pinned: 65.0,
        tolerance: 0.0,
        compute: |i| zeroed(&i.at_recognized) as f64,
    },
    Figure {
        key: "regime-diff/charge-off-zeroes-base-cost-aid-on-total-taxable",
        owner: "crates/regime-diff",
        unit: Unit::Count,
        label: "The same count on total taxable value — the base the corpus wrongly assumed, and \
                the measure of how much of that finding was the base",
        pinned: 81.0,
        tolerance: 0.0,
        compute: |i| zeroed(&i.at_total_taxable) as f64,
    },
    Figure {
        key: "regime-diff/districts-the-plan-pays-more",
        owner: "crates/regime-diff",
        unit: Unit::Count,
        label: "Districts better off under the Fair School Funding Plan than under the charge-off",
        pinned: 290.0,
        tolerance: 0.0,
        compute: |i| {
            i.at_recognized
                .iter()
                .filter(|d| d.total_difference().is_some_and(|t| t > 0.01))
                .count() as f64
        },
    },
    Figure {
        key: "regime-diff/districts-the-charge-off-pays-more",
        owner: "crates/regime-diff",
        unit: Unit::Count,
        label: "Districts better off under the charge-off than under the plan",
        pinned: 316.0,
        tolerance: 0.0,
        compute: |i| {
            i.at_recognized
                .iter()
                .filter(|d| d.total_difference().is_some_and(|t| t < -0.01))
                .count() as f64
        },
    },
    Figure {
        // Positive, and named for the direction it runs in, because that is how the three nodes
        // carrying it write it: "the median district is $45 per pupil worse off under the plan".
        // A figure exported as `-44.62` could not be bound to that sentence without the check
        // either ignoring the sign — which is the one thing #120 was about — or demanding prose
        // nobody would write.
        key: "regime-diff/median-shortfall-under-the-plan",
        owner: "crates/regime-diff",
        unit: Unit::Dollars,
        label: "How much less the median district receives per pupil under the plan than it would \
                have under a 23-mill charge-off on recognized valuation",
        pinned: 44.62,
        tolerance: 0.005,
        compute: |i| -median_difference(&i.at_recognized),
    },
    Figure {
        key: "regime-diff/recognized-valuation-deferred-share",
        owner: "crates/regime-diff",
        unit: Unit::Share,
        label: "How far recognized valuation sits below total taxable value statewide at TY2024",
        pinned: 0.082,
        tolerance: 0.00005,
        compute: |i| 1.0 - i.recognized_total / i.actual_total,
    },
    Figure {
        key: "regime-diff/recognized-valuation-deferred-value",
        owner: "crates/regime-diff",
        unit: Unit::Dollars,
        label: "The taxable value TY2024's reappraisals have not yet phased in, statewide",
        pinned: 34_500_000_000.0,
        tolerance: 50_000_000.0,
        compute: |i| i.actual_total - i.recognized_total,
    },
    Figure {
        key: "regime-diff/deferred-charge-off",
        owner: "crates/regime-diff",
        unit: Unit::Dollars,
        label: "The charge-off that deferral removes — deferred value at the terminal 23 mills",
        pinned: 793_000_000.0,
        tolerance: 500_000.0,
        compute: |i| (i.actual_total - i.recognized_total) * TERMINAL_MILLS / 1000.0,
    },
    Figure {
        key: "project/prek-sped-remainder-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2027 appropriation for preschool special education — the residual earmark of GRF \
                ALI 200540, and the limit its proration is set against",
        pinned: 153_976_832.0,
        tolerance: 0.0,
        compute: |_| enacted_200540(PRESCHOOL_REMAINDER),
    },
    Figure {
        key: "project/ali-200540-total-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "GRF ALI 200540, Special Education Enhancements, as enacted for FY2027",
        pinned: 193_272_426.0,
        tolerance: 0.0,
        compute: |_| enacted_200540(ALI_200540_TOTAL),
    },
    Figure {
        key: "project/ali-200540-actual-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same line in FY2025, as an actual rather than an appropriation — the year the \
                calculator's stale limit came from",
        pinned: 195_160_040.0,
        tolerance: 0.0,
        compute: |_| budget_analysis::special_education_enhancements(Edition::Enacted, ALI_200540_TOTAL).prior,
    },
    Figure {
        key: "project/prek-sped-program-total-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What preschool special education totals across the FY2027 model at the department's own \
                stated proration factor",
        pinned: 148_408_183.76,
        tolerance: 0.005,
        compute: prek_sped_program,
    },
    Figure {
        key: "project/prek-sped-headroom-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How far that total sits under the appropriation that governs it — the reason no proration \
                arises, against a calculator cell that says one does",
        pinned: 5_568_648.24,
        tolerance: 0.005,
        compute: |i| enacted_200540(PRESCHOOL_REMAINDER) - prek_sped_program(i),
    },
    Figure {
        key: "project/prek-sped-over-the-stale-limit",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And how far it sits over the $147,500,000 the calculator prints beside the factor, which \
                is the FY2025 estimate carried into an FY2027 sheet",
        pinned: 908_183.76,
        tolerance: 0.005,
        compute: |i| prek_sped_program(i) - project::panel::supplements::PREK_SPED_APPROPRIATION,
    },
    Figure {
        key: "project/enacted-foundation-aid-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Total foundation aid appropriated for FY2026, as enacted — not the $11.15 billion the \
                redbook proposed, which two nodes published under [verified]",
        pinned: 11_230_057_557.0,
        tolerance: 0.0,
        compute: |_| budget_analysis::foundation_aid(Edition::Enacted, TOTAL_FOUNDATION_AID).first,
    },
    Figure {
        key: "project/enacted-lottery-line-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Fund 7017 ALI 200612 inside that total, as enacted",
        pinned: 1_436_583_202.0,
        tolerance: 0.0,
        compute: |_| budget_analysis::foundation_aid(Edition::Enacted, LOTTERY_LINE).first,
    },
    Figure {
        key: "project/lottery-line-rose-at-enactment",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How much the lottery's line rose between the bill as introduced and the bill as enacted",
        pinned: 97_638_202.0,
        tolerance: 0.0,
        compute: |_| budget_analysis::enactment_movement(LOTTERY_LINE),
    },
    Figure {
        key: "project/foundation-aid-rose-at-enactment",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How much the whole foundation aid total rose over the same passage — less than the \
                lottery line alone did",
        pinned: 82_062_286.0,
        tolerance: 0.0,
        compute: |_| budget_analysis::enactment_movement(TOTAL_FOUNDATION_AID),
    },
    Figure {
        // Positive, with the direction in the key, on the convention
        // `regime-diff/median-shortfall-under-the-plan` set: prose writes "the other four lines
        // together fell $15,575,916", and the consumer's numeral reader does not read a sign.
        key: "project/foundation-lines-off-the-lottery-fell-at-enactment",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And how much the other four lines fell, which is the difference between those two: the \
                substitution argument as one subtraction",
        pinned: 15_575_916.0,
        tolerance: 0.0,
        compute: |_| -budget_analysis::enactment_movement_off_the_lottery_line(),
    },
    Figure {
        key: "project/foundation-appropriation-annual-movements",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Year-over-year movements in the foundation aid appropriation — the length of the series \
                every figure below is a summary of",
        pinned: 24.0,
        tolerance: 0.0,
        compute: |i| i.movements.len() as f64,
    },
    Figure {
        key: "project/foundation-appropriation-noise-floor-real",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The median absolute annual movement in foundation aid, in constant FY2025 dollars — the \
                floor below which a substitution cannot be read off the total at all",
        pinned: 235_900_000.0,
        tolerance: 100_000.0,
        compute: |_| project::appropriations::foundation_noise_floor(BASE),
    },
    Figure {
        key: "project/foundation-appropriation-mean-movement-real",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The mean of the same movements, which two years dominate and which is why the floor is \
                stated as a median",
        pinned: 349_300_000.0,
        tolerance: 100_000.0,
        compute: |i| { let m = movement_magnitudes(i); m.iter().sum::<f64>() / m.len() as f64 },
    },
    Figure {
        key: "project/foundation-appropriation-smallest-movement-real",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The quietest year in the series",
        pinned: 10_512_598.0,
        tolerance: 1.0,
        compute: |i| movement_magnitudes(i)[0],
    },
    Figure {
        key: "project/foundation-appropriation-largest-movement-real",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the loudest — the spread is the other half of why inference from the total fails",
        pinned: 1_514_161_257.0,
        tolerance: 1.0,
        compute: |i| *movement_magnitudes(i).last().expect("a non-empty series"),
    },
    Figure {
        key: "project/foundation-appropriation-rose-fy2012-real",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How much foundation aid moved in FY2012, the year the county student fund began \
                distributing casino money",
        pinned: 182_809_660.0,
        tolerance: 1.0,
        compute: |i| movement(i, 2012),
    },
    Figure {
        key: "project/foundation-appropriation-fell-fy2013-real",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And in FY2013 — both unremarkable among their neighbors, which is the null result",
        pinned: 100_531_931.0,
        tolerance: 1.0,
        compute: |i| movement(i, 2013),
    },
    // ── what the appropriation does to the self-correction ────────────────
    //
    // `project::transport::proration_under`. Parameterised by the rise in reported cost, not by
    // a fuel price: the pass-through is not identified and `the_fuel_response_the_panel_cannot_identify`
    // establishes that it cannot be from anything here.
    Figure {
        key: "project/sped-transport-factor-at-a-tenth-more-cost",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The special education transportation proration factor if reported costs rise a \
                tenth, against the appropriation the act set",
        pinned: 0.838_825_874_512_744_5,
        tolerance: 1e-9,
        compute: |_| {
            project::transport::proration_under(2027, 0.10)
                .expect("FY2027")
                .factor_districts_only
        },
    },
    // In dollars rather than as a share, because 1.05% is under `a_share_cannot_be_confused_with_a_
    // percentage`'s floor — a rate that small would survive its own hundredfold typo. The
    // percentage is derivable from this and the published payment, both of which are bound.
    Figure {
        key: "project/sped-transport-payment-increase-at-a-fifth-more-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a fifth more reported cost adds to what districts are actually paid — the \
                size of the cap on the formula's own correction",
        pinned: 1_924_671.48,
        tolerance: 1.0,
        compute: |_| {
            let base = project::transport::proration_under(2027, 0.0).expect("FY2027");
            let risen = project::transport::proration_under(2027, 0.20).expect("FY2027");
            risen.paid - base.paid
        },
    },
    Figure {
        key: "project/sped-transport-withheld-at-a-fifth-more-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what districts would then earn under (C) and (D) and not receive",
        pinned: 54_318_085.94,
        tolerance: 1.0,
        compute: |_| {
            project::transport::proration_under(2027, 0.20)
                .expect("FY2027")
                .withheld
        },
    },
    Figure {
        key: "project/sped-transport-rise-reaching-a-factor-of-eighty-five",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The rise in reported cost that carries the factor from 0.9175 down to 0.85",
        pinned: 0.084_661_884_494_116_27,
        tolerance: 1e-9,
        compute: |_| project::transport::rise_reaching(2027, 0.85).expect("reachable"),
    },
    // ── the parameters that do not index ──────────────────────────────────
    //
    // `project::indexation`. Two freeze vintages, three components, and one gradient. The
    // erosions are properties of the vintage alone, so one figure serves every FY2022 amount.
    Figure {
        key: "project/preschool-grant-real-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The preschool special education flat grant in FY2026 dollars — $4,000 nominal, \
                unmoved since FY2014",
        pinned: 5_604.56,
        tolerance: 0.01,
        compute: |_| frozen("preschool flat grant").real().expect("frozen"),
    },
    Figure {
        key: "project/preschool-grant-erosion",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What the preschool flat grant has lost in real terms across thirteen years of \
                nominal freeze",
        pinned: 0.2863,
        tolerance: 0.0001,
        compute: |_| frozen("preschool flat grant").erosion().expect("frozen"),
    },
    Figure {
        key: "project/dpia-per-pupil-real-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Disadvantaged Pupil Impact Aid's $422 in FY2026 dollars",
        pinned: 475.61,
        tolerance: 0.01,
        compute: |_| frozen("DPIA per pupil").real().expect("frozen"),
    },
    Figure {
        key: "project/gifted-coordinator-unit-real-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The gifted coordinator unit's legislated salary of $85,776 in FY2026 dollars",
        pinned: 96_672.30,
        tolerance: 0.01,
        compute: |_| frozen("gifted coordinator unit").real().expect("frozen"),
    },
    Figure {
        key: "project/erosion-since-fy2022",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What every amount set in FY2022 and unmoved since has lost — DPIA, and all five \
                gifted figures",
        pinned: 0.1127,
        tolerance: 0.0001,
        compute: |_| frozen("DPIA per pupil").erosion().expect("frozen"),
    },
    Figure {
        key: "project/frozen-parameters-shortfall-computed",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the three frozen components would pay across the FY2027 model had they held \
                their real value, less what they pay — before the guarantee",
        pinned: 133_152_626.93,
        tolerance: 1.0,
        compute: |i| project::indexation::statewide(&i.panel).computed,
    },
    Figure {
        key: "project/frozen-parameters-shortfall-delivered",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And how much of it would reach districts once the guarantee is applied",
        pinned: 104_298_429.45,
        tolerance: 1.0,
        compute: |i| project::indexation::statewide(&i.panel).delivered,
    },
    Figure {
        key: "project/frozen-parameters-shortfall-absorbed",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The difference: what guarantee floors absorb, which is the part of the freeze a \
                held district would not feel if it were reversed",
        pinned: 28_854_197.47,
        tolerance: 1.0,
        compute: |i| {
            let statewide = project::indexation::statewide(&i.panel);
            statewide.computed - statewide.delivered
        },
    },
    Figure {
        key: "project/frozen-parameters-shortfall-dpia",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The DPIA share of the shortfall — half of it, on size rather than on erosion",
        pinned: 66_703_817.98,
        tolerance: 1.0,
        compute: |i| {
            project::indexation::by_component(&i.panel)
                [&project::indexation::Component::Dpia]
        },
    },
    Figure {
        key: "project/frozen-parameters-shortfall-preschool",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The preschool share — 45% of the total, and the part no guarantee floor can \
                absorb, because it sits outside [H] Foundation Funding",
        pinned: 59_532_514.24,
        tolerance: 1.0,
        compute: |i| {
            project::indexation::by_component(&i.panel)
                [&project::indexation::Component::PreschoolSpecialEducation]
        },
    },
    Figure {
        key: "project/frozen-parameters-shortfall-gifted",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the gifted share, the smallest of the three",
        pinned: 6_916_294.71,
        tolerance: 1.0,
        compute: |i| {
            project::indexation::by_component(&i.panel)
                [&project::indexation::Component::Gifted]
        },
    },
    Figure {
        key: "project/frozen-parameters-poorest-quintile-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the freeze costs the poorest fifth of districts per pupil",
        pinned: 141.66,
        tolerance: 0.01,
        compute: |i| quintile_shortfall(&i.panel, 4),
    },
    Figure {
        key: "project/frozen-parameters-wealthiest-quintile-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the wealthiest fifth — a four-to-one gradient nothing in the statute chose",
        pinned: 34.69,
        tolerance: 0.01,
        compute: |i| quintile_shortfall(&i.panel, 0),
    },
    Figure {
        key: "dispersion/casino-distributed-fy2016",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The casino channel distributed to school districts in FY2016, the first complete \
                state fiscal year the per-district series reaches",
        pinned: 90_832_043.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2016],
    },
    Figure {
        key: "dispersion/casino-distributed-fy2017",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The casino channel distributed to school districts in FY2017",
        pinned: 89_356_178.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2017],
    },
    Figure {
        key: "dispersion/casino-distributed-fy2018",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The casino channel distributed to school districts in FY2018",
        pinned: 92_029_468.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2018],
    },
    Figure {
        key: "dispersion/casino-distributed-fy2019",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The casino channel distributed to school districts in FY2019",
        pinned: 93_928_002.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2019],
    },
    Figure {
        key: "dispersion/casino-distributed-fy2020",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The casino channel distributed to school districts in FY2020",
        pinned: 95_985_938.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2020],
    },
    Figure {
        key: "dispersion/casino-distributed-fy2021",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The same for FY2021 — the closure year, and the trough of the series",
        pinned: 73_873_805.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2021],
    },
    Figure {
        key: "dispersion/casino-distributed-fy2022",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The same for FY2022, the first year the channel exceeds the lottery movement that \
                was legible",
        pinned: 109_385_275.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2022],
    },
    Figure {
        key: "dispersion/casino-distributed-fy2023",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The casino channel distributed to school districts in FY2023",
        pinned: 113_107_108.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2023],
    },
    Figure {
        key: "dispersion/casino-distributed-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The same for FY2024 — the largest year, and still under half the noise floor",
        pinned: 114_177_214.0,
        tolerance: 1.0,
        compute: |i| i.casino[&2024],
    },
    Figure {
        key: "dispersion/income-tax-districts-fy2025",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "School districts with an income tax in force under R.C. Chapter 5748 in FY2025, \
                expired taxes and merged predecessors excluded",
        pinned: 210.0,
        tolerance: 0.0,
        compute: |_| dispersion::income_tax::in_force(2025).len() as f64,
    },
    Figure {
        key: "dispersion/income-tax-districts-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "School districts with an income tax in force in FY2024",
        pinned: 212.0,
        tolerance: 0.0,
        compute: |_| dispersion::income_tax::in_force(2024).len() as f64,
    },
    Figure {
        key: "dispersion/income-tax-earned-fy2025",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Of those in FY2025, the districts levying on the earned-income base",
        pinned: 64.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::income_tax::count_by_base(2025)
                .get(&dispersion::income_tax::Base::Earned)
                .copied()
                .unwrap_or_default() as f64
        },
    },
    Figure {
        key: "dispersion/income-tax-traditional-fy2025",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Of those in FY2025, the districts levying on the traditional base",
        pinned: 146.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::income_tax::count_by_base(2025)
                .get(&dispersion::income_tax::Base::Traditional)
                .copied()
                .unwrap_or_default() as f64
        },
    },
    Figure {
        key: "dispersion/income-tax-distributed-fy2025",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "School district income tax Taxation distributed in FY2025, every row of SD-2-Q4",
        pinned: 737_718_964.22,
        tolerance: 1.0,
        compute: |_| dispersion::income_tax::distributed(2025),
    },
    Figure {
        key: "dispersion/income-tax-distributed-fy2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "School district income tax Taxation distributed in FY2024",
        pinned: 680_506_527.29,
        tolerance: 1.0,
        compute: |_| dispersion::income_tax::distributed(2024),
    },
    Figure {
        key: "dispersion/income-tax-rural-small-town-fy2025",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Of the FY2025 levying districts, those the department types rural or small town",
        pinned: 193.0,
        tolerance: 0.0,
        compute: |_| dispersion::income_tax::rural_or_small_town_levying(2025) as f64,
    },
    Figure {
        key: "dispersion/income-tax-lowest-valuation-quarter-levying",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts in the lowest quarter of TY2024 valuation per pupil levying the tax in \
                FY2025",
        pinned: 35.0,
        tolerance: 0.0,
        compute: |_| dispersion::income_tax::levying_by_valuation_quartile(2024, 2025)[0].1 as f64,
    },
    Figure {
        key: "dispersion/income-tax-second-valuation-quarter-levying",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "The same count in the second quarter of valuation per pupil",
        pinned: 85.0,
        tolerance: 0.0,
        compute: |_| dispersion::income_tax::levying_by_valuation_quartile(2024, 2025)[1].1 as f64,
    },
    Figure {
        key: "dispersion/income-tax-levying-median-valuation",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Median TY2024 valuation per pupil of the districts levying the tax in FY2025",
        pinned: 242_147.57,
        tolerance: 1.0,
        compute: |_| {
            dispersion::income_tax::median_valuation(2024, 2025, |_| true)
                .0
                .unwrap_or_default()
        },
    },
    Figure {
        key: "dispersion/income-tax-non-levying-median-valuation",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "The same for the districts not levying it",
        pinned: 259_828.32,
        tolerance: 1.0,
        compute: |_| {
            dispersion::income_tax::median_valuation(2024, 2025, |_| true)
                .1
                .unwrap_or_default()
        },
    },
    Figure {
        key: "project/hb-96-refresh-run-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What moving the base cost reference year from FY2022 to FY2024 costs across the FY2027 \
                model, net of the formula transition supplement it reduces — the draft's only \
                provision, so the draft's cost is its cost",
        pinned: 207_501_066.63,
        tolerance: 0.005,
        compute: |i| i.refresh.cost().expect("the refresh prices"),
    },
    Figure {
        key: "project/hb-96-refresh-districts-lifted-off-the-guarantee",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the refresh lifts onto the formula — the only districts for which it changes \
                the kind of thing that determines their aid rather than the amount",
        pinned: 41.0,
        tolerance: 0.0,
        compute: |i| lifted_off_the_guarantee(&i.refresh),
    },
    Figure {
        // Positive, direction in the key: the prose is "the bill cuts $262.0 million".
        key: "project/fund-the-plan-run-cut",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the refresh, a half-retired guarantee and a lowered transportation floor \
                cost when they are run together",
        pinned: 325_561_810.57,
        tolerance: 0.005,
        compute: |i| -i.fund_the_plan.cost().expect("the draft prices"),
    },
    Figure {
        // The two channels of the figure above, because a lever now reaches each and a single
        // total standing for two programmes is what the split exists to prevent.
        key: "project/fund-the-plan-foundation-cut",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The core foundation funding half of that cut — what the draft cost before its \
                transportation provision could be priced",
        pinned: 143_877_698.81,
        tolerance: 0.005,
        compute: |i| -i.fund_the_plan.effect().foundation_cost(),
    },
    Figure {
        key: "project/fund-the-plan-transportation-cut",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the transportation half, which is the provision the draft could describe and \
                not cost for eleven phases",
        pinned: 118_105_482.288_4,
        tolerance: 0.005,
        compute: |i| -i.fund_the_plan.effect().transportation_cost(),
    },
    Figure {
        key: "project/fund-the-plan-provisions-costed-separately",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the same two provisions come to when each is priced alone and the two are added",
        pinned: 7_390_970.88,
        tolerance: 0.005,
        compute: |i| -i.fund_the_plan.attribution().iter().map(|a| a.cost).sum::<f64>(),
    },
    Figure {
        key: "project/fund-the-plan-interaction-residual",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The difference between those two, as a magnitude — the separate figures now \
                UNDERSTATE the cut by this much, where they used to overstate it, because \
                provisions 2 and 6 are inert apart and compound together. The sign is pinned in \
                `a_draft_cannot_hide_what_it_did_not_price.rs`; this manifest carries magnitudes",
        pinned: 318_170_839.69,
        tolerance: 0.005,
        compute: |i| -i.fund_the_plan.residual().expect("the draft prices"),
    },
    Figure {
        key: "project/school-districts-in-two-or-more-house-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "School districts with population in more than one House district — the reason there is no \
                published crosswalk and no clean one to publish",
        pinned: 339.0,
        tolerance: 0.0,
        compute: |i| house_reach(i).values().filter(|seats| **seats >= 2).count() as f64,
    },
    Figure {
        key: "project/house-districts-columbus-city-reaches",
        owner: "crates/project",
        unit: Unit::Count,
        label: "House seats the most-divided school district has population in",
        pinned: 11.0,
        tolerance: 0.0,
        compute: |i| *house_reach(i).values().max().expect("a non-empty crosswalk") as f64,
    },
    Figure {
        key: "project/ohio-under-eighteen-share",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Ohio's under-18 share of population, which is the weight school funding is apportioned \
                across House seats by — not total population, which would weight a seat full of \
                retirees the same as one full of families",
        pinned: 0.2197,
        tolerance: 0.00005,
        compute: |i| { let pop: f64 = i.house.iter().map(|o| o.population).sum(); i.house.iter().map(|o| o.population_under_18).sum::<f64>() / pop },
    },
    // `formula-component/temporary-transitional-aid-guarantee` and the eight other nodes that
    // state its count. This is the single most-repeated computed number in the corpus -- nine
    // nodes across five classes write "294 of 609" -- and until #158 not one of them was bound,
    // which is the shape of the failure #120 was filed about rather than a near miss.
    Figure {
        key: "project/districts-on-the-guarantee",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the temporary transitional aid guarantee pays in FY2027 -- the terminal \
                year, at a phase-in of 100%",
        pinned: 294.0,
        tolerance: 0.0,
        compute: |i| on_the_guarantee(i).len() as f64,
    },
    // The clawback, which is why the same node's own identity does not close for sixteen FY2025
    // districts. Bound because the first reading of that shortfall here was a wrong mechanism
    // invented to explain it, when the node already wrote the right one down.
    Figure {
        key: "project/fy2025-open-enrolment-clawback-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts carrying an open-enrollment clawback in the FY2025 payment report -- more \
                than it reduces, because the guarantee is a floor at zero",
        pinned: 41.0,
        tolerance: 0.0,
        compute: |_| {
            project::baseline::frame()
                .iter()
                .filter(|row| row.open_enrollment_adjustment > 0.0)
                .count() as f64
        },
    },
    Figure {
        key: "project/fy2025-open-enrolment-clawback-reduces",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of those, the districts also on the guarantee -- the only ones the clawback takes \
                anything from, and exactly the districts paid less than their funding base",
        pinned: 16.0,
        tolerance: 0.0,
        compute: |_| {
            project::baseline::frame()
                .iter()
                .filter(|row| row.open_enrollment_adjustment > 0.0 && row.on_guarantee())
                .count() as f64
        },
    },
    // R.C. 3317.011's staffing floors, priced. The base cost node had carried their
    // distributional consequence on a think-tank's account and as an inference for as long as it
    // has existed; #389 asked what they are worth and these are the four numbers that answer it.
    Figure {
        key: "project/staffing-floors-in-base-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What R.C. 3317.011's seven staffing floors add to Ohio's aggregate base cost in \
                FY2027, net of the two ceilings beside them",
        pinned: 187_146_074.83,
        tolerance: 0.01,
        compute: |i| {
            let floors: f64 = project::staffing_minimums::census(&i.panel)
                .iter()
                .map(project::staffing_minimums::Census::total)
                .sum();
            let ceilings: f64 = project::staffing_minimums::ceilings(&i.panel)
                .iter()
                .map(|c| c.2)
                .sum();
            floors - ceilings
        },
    },
    Figure {
        key: "project/staffing-floors-in-state-aid",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the same floors are worth in state aid -- more than five sixths of the base \
                cost, because local capacity does not move when base cost does",
        pinned: 156_371_577.58,
        tolerance: 0.01,
        compute: |i| {
            -project::staffing_minimums::without_the_floors(&i.panel)
                .iter()
                .map(|row| row.aid_delta)
                .sum::<f64>()
        },
    },
    Figure {
        key: "project/districts-the-staffing-floors-keep-off-the-guarantee",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts that would fall onto the temporary transitional aid guarantee if the \
                staffing floors were struck out of R.C. 3317.011",
        pinned: 46.0,
        tolerance: 0.0,
        compute: |i| {
            project::staffing_minimums::without_the_floors(&i.panel)
                .iter()
                .filter(|row| row.newly_guaranteed())
                .count() as f64
        },
    },
    Figure {
        key: "project/districts-whose-marginal-pupil-is-below-their-average",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose marginal pupil costs less than 95% of their average pupil -- the \
                wedge the floors open, measured at each district\u{2019}s own enrollment",
        pinned: 313.0,
        tolerance: 0.0,
        compute: |i| {
            let factors = foundation::StatewideFactors::fy2027();
            i.panel
                .iter()
                .filter(|d| d.base_cost_adm() > project::staffing_minimums::HALF_WINDOW)
                .filter(|d| {
                    project::staffing_minimums::wedge(&d.enrollment, d.base_cost_adm(), &factors)
                        .ratio()
                        < 0.95
                })
                .count() as f64
        },
    },
    // The one staffing floor a published count can be set against. #408 opened the profile
    // report's personnel block and found one count, administrators; these three are the level
    // and the gradient of employed against funded for it.
    Figure {
        key: "project/districts-employing-fewer-administrators-than-funded",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose FY2024 FTE administrators are fewer than the four administrator \
                elements of R.C. 3317.011 fund at their own enrollment",
        pinned: 47.0,
        tolerance: 0.0,
        compute: |i| {
            project::administrator_staffing::districts(&i.profile, &i.panel)
                .iter()
                .filter(|d| d.employed < d.funded.total())
                .count() as f64
        },
    },
    Figure {
        key: "project/administrator-multiple-below-the-floor-threshold",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Median employed-to-funded administrators among the districts under 1,500 ADM, \
                where the two-administrator floor binds",
        pinned: 1.5156,
        tolerance: 0.0005,
        compute: |i| {
            let rows = project::administrator_staffing::districts(&i.profile, &i.panel);
            project::administrator_staffing::band(
                &rows.iter().filter(|d| d.floored()).collect::<Vec<_>>(),
            )
            .multiple
        },
    },
    Figure {
        key: "project/administrator-multiple-above-the-floor-threshold",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same median among the districts at or above 1,500 ADM, where it does not",
        pinned: 1.8354,
        tolerance: 0.0005,
        compute: |i| {
            let rows = project::administrator_staffing::districts(&i.profile, &i.panel);
            project::administrator_staffing::band(
                &rows.iter().filter(|d| !d.floored()).collect::<Vec<_>>(),
            )
            .multiple
        },
    },
    // The ends of #447's band chart, and the two numbers it is captioned with. The rows between
    // are held by `mise run //:generated` diffing crates/series.json; these six are what a reader
    // quotes off the picture, so they are ordinary figures the corpus binds.
    Figure {
        key: "project/administrators-funded-in-the-smallest-sextile",
        owner: "crates/project",
        unit: Unit::Positions,
        label: "What the four administrator elements of R.C. 3317.011 fund at the median \
                enrollment of the smallest sixth of districts by FY2024 enrolled ADM",
        pinned: 5.23,
        tolerance: 0.005,
        compute: |i| {
            let rows = project::administrator_staffing::districts(&i.profile, &i.panel);
            project::administrator_staffing::sextiles(&rows)
                .first()
                .expect("sextiles returns six bands")
                .funded
        },
    },
    Figure {
        key: "project/administrators-employed-in-the-smallest-sextile",
        owner: "crates/project",
        unit: Unit::Positions,
        label: "The median FY2024 FTE administrators the District Profile Report counts in the \
                smallest sixth of districts by enrolled ADM",
        pinned: 6.25,
        tolerance: 0.005,
        compute: |i| {
            let rows = project::administrator_staffing::districts(&i.profile, &i.panel);
            project::administrator_staffing::sextiles(&rows)
                .first()
                .expect("sextiles returns six bands")
                .employed
        },
    },
    Figure {
        key: "project/administrators-funded-in-the-largest-sextile",
        owner: "crates/project",
        unit: Unit::Positions,
        label: "What the same four elements fund at the median enrollment of the largest sixth of \
                districts by FY2024 enrolled ADM",
        pinned: 20.69,
        tolerance: 0.005,
        compute: |i| {
            let rows = project::administrator_staffing::districts(&i.profile, &i.panel);
            project::administrator_staffing::sextiles(&rows)
                .last()
                .expect("sextiles returns six bands")
                .funded
        },
    },
    Figure {
        key: "project/administrators-employed-in-the-largest-sextile",
        owner: "crates/project",
        unit: Unit::Positions,
        label: "The median FY2024 FTE administrators the report counts in the largest sixth of \
                districts by enrolled ADM",
        pinned: 39.0,
        tolerance: 0.005,
        compute: |i| {
            let rows = project::administrator_staffing::districts(&i.profile, &i.panel);
            project::administrator_staffing::sextiles(&rows)
                .last()
                .expect("sextiles returns six bands")
                .employed
        },
    },
    Figure {
        key: "project/the-administrator-floors-adm-threshold",
        owner: "crates/project",
        unit: Unit::Count,
        // A statutory integer rather than a measured enrolment, which is why it is a count and
        // compared exactly: R.C. 3317.011(F)(3) says one thousand five hundred, and the prose
        // that writes 1,500 is quoting the section rather than reporting an ADM.
        label: "The base cost enrolled ADM below which R.C. 3317.011(F)(3) funds two other \
                district administrators whatever the enrollment",
        pinned: 1500.0,
        tolerance: 0.0,
        compute: |_| project::administrator_staffing::threshold(),
    },
    Figure {
        key: "project/administrators-employed-for-every-one-funded",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "FY2024 FTE administrators employed statewide for every one the four administrator \
                elements of R.C. 3317.011 fund at districts' own enrollment",
        pinned: 1.9664,
        tolerance: 0.0005,
        compute: |i| {
            let rows = project::administrator_staffing::districts(&i.profile, &i.panel);
            let employed: f64 = rows.iter().map(|d| d.employed).sum();
            let funded: f64 = rows.iter().map(|d| d.funded.total()).sum();
            employed / funded
        },
    },
    // Targeted assistance's capacity tier, which is the plan's second size-dependent term and
    // the one nothing had named. #389 accounted for half of the guarantee's size curve with the
    // staffing floors and read the residual as "not size"; these four say what it is.
    Figure {
        key: "project/targeted-assistance-capacity-tier",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What R.C. 3317.0217's capacity tier pays in FY2027 -- eight mills of the \
                shortfall of a district's total weighted wealth below the median district's",
        pinned: 334_036_712.23,
        tolerance: 0.01,
        compute: |i| {
            i.panel
                .iter()
                .map(|d| d.targeted_assistance.capacity_amount)
                .sum()
        },
    },
    Figure {
        key: "project/capacity-tier-index-on-enrolment",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The slope of ln(total weighted wealth) on ln(base cost enrolled ADM) -- the tier \
                indexes a total, and a total is proportional to the pupils under it",
        pinned: 0.985_481,
        tolerance: 0.000_001,
        compute: |i| project::size_terms::what_the_index_measures(&i.panel).total.coefficients[1],
    },
    // The other three cells of the table the slope above opens. #417 stated all four and bound
    // one, which was enough while the four were prose and stopped being enough when #442 drew
    // them: the two numbers printed on a fitted panel are its slope and its r-squared, and those
    // are what a reader quotes off a chart. A panel whose r-squared no figure pins is a panel
    // that can drift without the figure gate noticing — the same trap as binding a net and not
    // its terms.
    Figure {
        key: "project/capacity-tier-index-on-enrolment-fit",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How much of the variance in ln(total weighted wealth) enrolled ADM alone \
                accounts for -- four fifths of it",
        pinned: 0.812_600,
        tolerance: 0.000_001,
        compute: |i| project::size_terms::what_the_index_measures(&i.panel).total.r_squared,
    },
    Figure {
        key: "project/wealth-per-pupil-index-on-enrolment-negative",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The slope of ln(weighted wealth per resident pupil) on ln(base cost enrolled \
                ADM), as a magnitude -- the quantity the tier names has no size gradient at all",
        pinned: 0.042_899,
        tolerance: 0.000_001,
        compute: |i| {
            project::size_terms::what_the_index_measures(&i.panel)
                .per_pupil
                .coefficients[1]
                .abs()
        },
    },
    Figure {
        key: "project/wealth-per-pupil-index-on-enrolment-fit",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How much of the variance in ln(weighted wealth per resident pupil) enrolled ADM \
                accounts for -- under a hundredth",
        pinned: 0.008_526,
        tolerance: 0.000_001,
        compute: |i| project::size_terms::what_the_index_measures(&i.panel).per_pupil.r_squared,
    },
    Figure {
        key: "project/districts-the-capacity-tier-keeps-off-the-guarantee",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts that would fall onto the temporary transitional aid guarantee if the \
                capacity tier were struck out of R.C. 3317.0217",
        pinned: 87.0,
        tolerance: 0.0,
        compute: |i| {
            project::size_terms::striking_out(
                &i.panel,
                &[project::size_terms::Change::CapacityTierStruckOut],
            )
            .iter()
            .filter(|row| row.newly_guaranteed())
            .count() as f64
        },
    },
    Figure {
        key: "project/guarantee-first-to-third-gap",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The guarantee's non-monotonicity as one number: districts the third ADM sextile \
                holds above the smallest, which is 0 once both size-dependent terms are struck out",
        pinned: 53.0,
        tolerance: 0.0,
        compute: |i| {
            project::size_terms::first_to_third_gap(project::size_terms::guaranteed_by_sextile(
                &i.panel,
                &[],
            )) as f64
        },
    },
    Figure {
        key: "project/guarantee-anchor-per-pupil-gradient",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "[H2] per FY2020 pupil in the smallest ADM sextile over the largest -- the \
                anchor's own gradient in district size, monotone across all six bands",
        pinned: 2.039_6,
        tolerance: 0.000_1,
        compute: |i| {
            let bands = project::size_terms::anchor_per_pupil(&i.panel);
            bands[0] / bands[5]
        },
    },
    // What the capacity tier does at the small end, which is what its 200/400/600 ramp is for.
    // The tier pays a millage on a shortfall between two whole-district totals, so its amount has
    // a positive limit as enrolment falls and no pupil count divides it. #418.
    Figure {
        key: "project/capacity-tier-limit-at-no-wealth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Eight mills of the median district's weighted wealth -- what R.C. 3317.0217(B) \
                approaches for a district of no wealth whatever, however few pupils it has",
        pinned: 3_137_210.45,
        tolerance: 0.01,
        compute: |_| {
            project::panel::categoricals::TA_CAPACITY_RATE
                * project::panel::categoricals::TA_MEDIAN_WEIGHTED_WEALTH
        },
    },
    Figure {
        key: "project/capacity-tier-full-rate-ceiling-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The most the capacity tier draws per enrolled pupil in any district it pays in \
                full -- the bar every district on the cliff or the 5% shelf clears unramped",
        pinned: 3_773.82,
        tolerance: 0.01,
        compute: |i| {
            i.panel
                .iter()
                .filter(|d| {
                    project::panel::categoricals::TargetedAssistance::capacity_size_share(
                        d.current_year_adm,
                    ) >= 1.0
                })
                .map(|d| project::size_terms::capacity_tier_unramped(d) / d.current_year_adm)
                .fold(0.0_f64, f64::max)
        },
    },
    Figure {
        key: "project/districts-on-the-capacity-cliff-or-shelf",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts at or below 400 enrolled ADM -- the ones R.C. 3317.0217(B)(4) pays \
                nothing or five per cent of the capacity amount",
        pinned: 17.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|d| {
                    d.current_year_adm <= project::panel::categoricals::TA_CAPACITY_RAMP_START
                })
                .count() as f64
        },
    },
    // The interpolation weight, recovered per district rather than read off the header cell that
    // states it. The FY2027 panel is at 1.0, where a wrong multiplier is invisible.
    Figure {
        key: "project/fy2026-general-phase-in",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The FY2026 general phase-in, solved from each district's own base, computed and \
                step columns -- identical on all 610 districts with a span wide enough to divide",
        pinned: 0.8333,
        tolerance: 0.0000005,
        compute: |_| {
            let mut weights: Vec<f64> = project::prior_model::frame()
                .iter()
                .filter(|row| (row.foundation_calculated - row.funding_base).abs() >= 1_000.0)
                .map(|row| row.foundation_phase_in / (row.foundation_calculated - row.funding_base))
                .collect();
            weights.sort_by(f64::total_cmp);
            weights[weights.len() / 2]
        },
    },
    // The projected block. `tolerance` is how far the calculator may drift from the pin, not how
    // precisely the corpus writes the figure — the prose comparison is a separate half-step check
    // in `corpusFigures.ts`. `report::forecast` is deterministic over a committed panel, so the
    // only slack these need is the pin's own written precision, and a cent is the convention every
    // other exact figure here uses.
    Figure {
        key: "project/statewide-adm-fy2032",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Statewide enrolled ADM projected to FY2032 by the shipped method",
        pinned: 1_384_244.862_5,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032.adm,
    },
    Figure {
        key: "project/statewide-adm-fy2036",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Statewide enrolled ADM projected to FY2036, the feed's horizon \u{2014} twelve \
                pupils below the FY2032 figure, four years earlier",
        pinned: 1_384_232.417_4,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2036.adm,
    },
    Figure {
        key: "project/statewide-adm-fy2036-undamped",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "The same projection undamped, which the backtest finds very nearly unbiased",
        pinned: 1_290_679.717_1,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2036_undamped.adm,
    },
    Figure {
        key: "project/damping-holds-adm-above-the-undamped-trend",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Pupils the damping holds the FY2036 projection above the undamped trend",
        pinned: 93_552.700_2,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2036.adm - i.forecasts.fy2036_undamped.adm,
    },
    Figure {
        key: "project/damping-move-statewide-adm-fy2036",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Pupils that moving the damping from 0.85 to 0.30 adds to the FY2036 projection, \
                under the shrunk rate the feed runs",
        pinned: 45_293.897_0,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2036.adm - i.forecasts.fy2036_at_the_old_convention.adm,
    },
    Figure {
        key: "project/damping-move-realized-aid-fy2036",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the same move does to realized state aid at FY2036 \u{2014} proportionally \
                about two fifths of the enrollment move, because the guarantee absorbs most of it",
        pinned: 101_033_524.939_1,
        tolerance: 0.01,
        compute: |i| {
            i.forecasts.fy2036.realized_aid - i.forecasts.fy2036_at_the_old_convention.realized_aid
        },
    },
    Figure {
        key: "project/districts-on-the-guarantee-fy2036",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the guarantee pays at FY2036 under the shipped projection",
        pinned: 312.0,
        tolerance: 0.0,
        compute: |i| i.forecasts.fy2036.on_guarantee as f64,
    },
    Figure {
        key: "project/districts-on-the-guarantee-fy2036-at-the-old-damping",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The same count at the 0.85 damping, which is the other end of the corpus's \
                44-district move",
        pinned: 356.0,
        tolerance: 0.0,
        compute: |i| i.forecasts.fy2036_at_the_old_convention.on_guarantee as f64,
    },
    // ---- the guarantee's anchor, and what a rolling one costs ------------------------------
    // `formula-component/temporary-transitional-aid-guarantee` says a fixed anchor "erodes by
    // construction" and now says what the obvious alternative costs. Every figure that sentence
    // rests on is here, because a priced alternative quoted only in prose is the #120 shape.
    Figure {
        key: "project/guarantee-on-a-prior-year-anchor",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the guarantee writes in FY2027 if its floor is each district's own prior \
                year rather than FY2020 \u{2014} a ratchet, so dearer and not cheaper",
        pinned: 1_025_415_233.33,
        tolerance: 0.01,
        compute: |i| i.anchors.fy2027_prior_year.guarantee,
    },
    Figure {
        key: "project/districts-held-on-a-prior-year-anchor",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts it holds, against the 294 the enacted anchor holds",
        pinned: 455.0,
        tolerance: 0.0,
        compute: |i| i.anchors.fy2027_prior_year.on_the_floor as f64,
    },
    Figure {
        key: "project/guarantee-at-fy2032-as-enacted",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The guarantee walked to FY2032 under the anchor R.C. 3317.019 names",
        pinned: 932_058_575.71,
        tolerance: 0.01,
        compute: |i| i.anchors.fy2032_as_enacted.guarantee,
    },
    Figure {
        key: "project/guarantee-at-fy2032-on-a-prior-year-anchor",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same under a prior-year ratchet, which holds 565 districts against 312",
        pinned: 989_357_266.79,
        tolerance: 0.01,
        compute: |i| i.anchors.fy2032_prior_year.guarantee,
    },
    Figure {
        key: "project/guarantee-at-fy2032-with-the-annual-fall-capped",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And with each district's annual fall capped at 2% instead \u{2014} the only \
                rolling shape that follows a district down",
        pinned: 665_088_656.83,
        tolerance: 0.01,
        compute: |i| i.anchors.fy2032_capped.guarantee,
    },
    Figure {
        key: "project/districts-held-with-the-annual-fall-capped",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the 2% cap holds at FY2032",
        pinned: 246.0,
        tolerance: 0.0,
        compute: |i| i.anchors.fy2032_capped.on_the_floor as f64,
    },
    Figure {
        key: "project/the-anchors-shape-absorbed-by-the-backstop",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share of what a 2% cap takes off the enrollment cluster's guarantee that \
                `[K]` puts straight back \u{2014} the anchor's shape is not a saving either",
        pinned: 0.960_269_710_2,
        tolerance: 1e-9,
        compute: |i| {
            project::rolling_anchor::absorbed(
                &i.anchors.fy2032_cluster_as_enacted,
                &i.anchors.fy2032_cluster_capped,
            )
        },
    },
    Figure {
        key: "project/the-clusters-held-share-under-a-capped-anchor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share of the 89 districts' total state support arriving through a \
                hold-harmless at FY2036 under the 2% cap, against 26.94% as enacted \u{2014} the \
                quantity no anchor shape moves",
        pinned: 0.268_1,
        tolerance: 0.0005,
        compute: |i| i.anchors.fy2036_cluster_capped.held_share(),
    },
    // ---- who each rule reaches outside the cluster ----------------------------------------
    // The same node states, for every anchor rule and every one of #400's shapes, who the money
    // reaches outside the 89 by wealth and by poverty. Each of these is a difference between two
    // runs on total state support, cut into fifths, and every one is stated against the enacted
    // anchor's own population — which holds none of the least-wealthy fifth and 77 of the
    // wealthiest. Bound because a gradient is a delta, and a delta on a measure that has already
    // widened once is exactly what `bound-levels-do-not-protect-deltas` is about.
    Figure {
        key: "project/wealthiest-fifth-held-by-the-enacted-anchor-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 105 wealthiest districts outside the enrollment cluster, how many the \
                FY2027 guarantee holds \u{2014} against none of the 103 least wealthy",
        pinned: 77.0,
        tolerance: 0.0,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.rolling_count,
                    project::anchor_incidence::Axis::Valuation,
                    5,
                )
                .held_as_enacted as f64
        },
    },
    Figure {
        key: "project/a-ratchets-gain-per-pupil-in-the-least-wealthy-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a prior-year ratchet adds per pupil to the least-wealthy fifth of districts \
                outside the cluster at FY2032, on total state support",
        pinned: 138.58,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.ratchet_fy2032,
                    project::anchor_incidence::Axis::Valuation,
                    1,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/a-ratchets-gain-per-pupil-in-the-wealthiest-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And to the wealthiest fifth \u{2014} thirty-seven times less",
        pinned: 3.75,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.ratchet_fy2032,
                    project::anchor_incidence::Axis::Valuation,
                    5,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/a-ratchets-gain-per-pupil-in-the-poorest-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same ratchet by economically disadvantaged share: what it adds per pupil to \
                the poorest fifth, against $4.06 to the least poor",
        pinned: 108.08,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.ratchet_fy2032,
                    project::anchor_incidence::Axis::Poverty,
                    5,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/districts-outside-the-cluster-a-ratchet-reaches",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts outside the cluster whose total state support a ratchet raises at \
                FY2032; none falls",
        pinned: 253.0,
        tolerance: 0.0,
        compute: |i| i.reach.spread(&i.reach.ratchet_fy2032).gainers as f64,
    },
    Figure {
        key: "project/a-caps-cut-per-pupil-in-the-fourth-wealth-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 2% cap on the annual fall takes per pupil from the fourth fifth of \
                districts by valuation at FY2032, on total state support \u{2014} against \
                nothing from the least wealthy",
        pinned: 83.51,
        tolerance: 0.005,
        compute: |i| {
            -i.reach
                .fifth(
                    &i.reach.capped_fy2032,
                    project::anchor_incidence::Axis::Valuation,
                    4,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/a-caps-cut-per-pupil-in-the-poorest-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And from the poorest fifth by disadvantaged share \u{2014} against $101.52 from \
                the second-least-poor",
        pinned: 5.33,
        tolerance: 0.005,
        compute: |i| {
            -i.reach
                .fifth(
                    &i.reach.capped_fy2032,
                    project::anchor_incidence::Axis::Poverty,
                    5,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/the-caps-cut-to-the-poorest-fifth-returned-by-the-backstop",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share of what the 2% cap takes off the poorest fifth\u{2019}s guarantee that \
                `[K]` puts straight back",
        pinned: 0.934,
        tolerance: 0.001,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.capped_fy2032,
                    project::anchor_incidence::Axis::Poverty,
                    5,
                )
                .absorbed_share()
        },
    },
    Figure {
        key: "project/the-caps-cut-to-the-least-poor-fifth-returned-by-the-backstop",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The same for the least-poor fifth \u{2014} the backstop catches the poor and not \
                the wealthy",
        pinned: 0.3589,
        tolerance: 0.001,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.capped_fy2032,
                    project::anchor_incidence::Axis::Poverty,
                    1,
                )
                .absorbed_share()
        },
    },
    Figure {
        key: "project/districts-outside-the-cluster-a-cap-cuts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts outside the cluster whose total state support the 2% cap lowers at \
                FY2032; one rises",
        pinned: 145.0,
        tolerance: 0.0,
        compute: |i| i.reach.spread(&i.reach.capped_fy2032).losers as f64,
    },
    Figure {
        key: "project/the-gentle-caps-gainers-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts outside the cluster a 1% cap raises at FY2036 undamped \u{2014} the \
                aggregate increase #390 found is these against the 119 it lowers",
        pinned: 112.0,
        tolerance: 0.0,
        compute: |i| i.reach.spread(&i.reach.gentle_cap_fy2036).gainers as f64,
    },
    Figure {
        key: "project/the-gentle-caps-losers-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And the districts it lowers",
        pinned: 119.0,
        tolerance: 0.0,
        compute: |i| i.reach.spread(&i.reach.gentle_cap_fy2036).losers as f64,
    },
    Figure {
        key: "project/what-the-gentle-caps-gainers-gain",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the 112 gain between them, in total state support",
        pinned: 53_969_540.19,
        tolerance: 0.005,
        compute: |i| i.reach.spread(&i.reach.gentle_cap_fy2036).gained,
    },
    Figure {
        key: "project/what-the-gentle-caps-losers-lose",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the 119 lose between them \u{2014} the net is the difference of two \
                numbers several times its size",
        pinned: 43_682_096.56,
        tolerance: 0.005,
        compute: |i| i.reach.spread(&i.reach.gentle_cap_fy2036).lost,
    },
    Figure {
        key: "project/the-gentle-caps-gain-per-pupil-in-the-least-wealthy-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the 1% cap adds per pupil to the least-wealthy fifth at FY2036",
        pinned: 141.73,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.gentle_cap_fy2036,
                    project::anchor_incidence::Axis::Valuation,
                    1,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/the-gentle-caps-cut-per-pupil-in-the-wealthiest-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it takes per pupil from the wealthiest fifth in the same year",
        pinned: 55.40,
        tolerance: 0.005,
        compute: |i| {
            -i.reach
                .fifth(
                    &i.reach.gentle_cap_fy2036,
                    project::anchor_incidence::Axis::Valuation,
                    5,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/the-gentle-caps-ten-largest-gainers-share",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share of the 1% cap\u{2019}s gain held by its ten largest gainers \u{2014} \
                broad, not a few large districts",
        pinned: 0.3649,
        tolerance: 0.001,
        compute: |i| {
            i.reach
                .spread(&i.reach.gentle_cap_fy2036)
                .top_ten_share_of_gains
        },
    },
    Figure {
        key: "project/the-rolling-counts-gain-per-pupil-in-the-least-wealthy-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What paying on the rolling pupil count adds per pupil to the least-wealthy fifth \
                outside the cluster, on total state support",
        pinned: 166.55,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.rolling_count,
                    project::anchor_incidence::Axis::Valuation,
                    1,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/the-rolling-counts-gain-per-pupil-in-the-wealthiest-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And to the wealthiest fifth \u{2014} the same gradient as the ratchet, for the \
                same reason",
        pinned: 11.43,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.rolling_count,
                    project::anchor_incidence::Axis::Valuation,
                    5,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/the-mirror-inside-h-per-pupil-in-the-wealthiest-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the mirrored `[M]` written inside `[H]` delivers per pupil to the wealthiest \
                fifth, against $114.22 to the least wealthy",
        pinned: 20.42,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.mirror_inside,
                    project::anchor_incidence::Axis::Valuation,
                    5,
                )
                .per_pupil()
        },
    },
    // ---- #444: the baseline the small multiples are read against -------------------------
    // The enacted anchor's own population, stated as three numbers rather than one, because a
    // panel of seven rules is read against it and a caption that names a band has to name its
    // size. The 77 above is the fourth of them.
    Figure {
        key: "project/least-wealthy-fifth-held-by-the-enacted-anchor-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 103 least-wealthy districts outside the enrollment cluster, how many the \
                FY2027 guarantee holds \u{2014} the zero every alternative rule is a change from",
        pinned: 0.0,
        tolerance: 0.0,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.rolling_count,
                    project::anchor_incidence::Axis::Valuation,
                    1,
                )
                .held_as_enacted as f64
        },
    },
    Figure {
        key: "project/districts-in-the-least-wealthy-fifth-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts in the least-wealthy fifth by valuation per pupil, outside the cluster",
        pinned: 103.0,
        tolerance: 0.0,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.rolling_count,
                    project::anchor_incidence::Axis::Valuation,
                    1,
                )
                .districts as f64
        },
    },
    Figure {
        key: "project/districts-in-the-wealthiest-fifth-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts in the wealthiest fifth by valuation per pupil, outside the cluster \
                \u{2014} two more than the least wealthy, because 520 does not divide by five",
        pinned: 105.0,
        tolerance: 0.0,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.rolling_count,
                    project::anchor_incidence::Axis::Valuation,
                    5,
                )
                .districts as f64
        },
    },
    // ---- #444: the two ends of the disadvantaged-share panel ------------------------------
    // The endpoint rule over `project/what-each-anchor-rule-pays-by-disadvantaged-share`, whose
    // extremes are not the extremes of the wealth panel: the widest payment on this axis is the
    // mirror beside every floor in the middle fifth, and the deepest cut is the 2% cap in the
    // second-least-poor, neither of which is an end of the column it sits in.
    Figure {
        key: "project/the-mirror-beside-gain-per-pupil-in-the-third-poverty-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The most any rule here pays per pupil on the disadvantaged-share axis: what \
                `[M]` mirrored beside every floor adds to the middle fifth",
        pinned: 144.27,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.mirror_beside,
                    project::anchor_incidence::Axis::Poverty,
                    3,
                )
                .per_pupil()
        },
    },
    Figure {
        key: "project/a-caps-cut-per-pupil-in-the-second-poverty-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the deepest cut on that axis: what a 2% cap takes per pupil from the \
                second-least-poor fifth \u{2014} nineteen times what it takes from the poorest",
        pinned: 101.52,
        tolerance: 0.005,
        compute: |i| {
            -i.reach
                .fifth(
                    &i.reach.capped_fy2032,
                    project::anchor_incidence::Axis::Poverty,
                    2,
                )
                .per_pupil()
        },
    },
    // ---- #444: what each rule costs on both axes at once -----------------------------------
    // The fourteen coordinates of `project/what-each-anchor-rule-costs-on-both-axes`, summed
    // over the 520 districts outside the cluster. Every one is pinned because a plane of seven
    // named points is quoted point by point, and because the finding is a *pair* of signs: three
    // of these rules write less guarantee than the enacted anchor and pay more total state
    // support, which is a sentence about both numbers and neither alone.
    //
    // Direction is in the key, as everywhere else here — `-cut` where the rule takes and
    // `-gain` where it adds, with `compute` negating so the pin is a magnitude. The two rules
    // that move the guarantee by nothing are written `-written` and pinned at zero, because
    // there is no direction to name.
    Figure {
        key: "project/a-ratchets-guarantee-written-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a prior-year ratchet adds to the guarantee written outside the cluster at \
                FY2032, against the enacted anchor",
        pinned: 57298691.08,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.ratchet_fy2032).guarantee_delta,
    },
    Figure {
        key: "project/a-ratchets-total-state-support-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it adds to total state support there \u{2014} the one rule priced here \
                whose two axes agree in sign and in size",
        pinned: 52907613.45,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.ratchet_fy2032).delta,
    },
    Figure {
        key: "project/a-caps-guarantee-cut-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 2% cap on the annual fall takes off the guarantee written outside the \
                cluster at FY2032",
        pinned: 167560640.40,
        tolerance: 0.01,
        compute: |i| -i.reach.aggregate(&i.reach.capped_fy2032).guarantee_delta,
    },
    Figure {
        key: "project/a-caps-total-state-support-cut-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it takes off total state support there \u{2014} a third of the \
                guarantee it cut, because `[K]` puts the rest back",
        pinned: 59356083.89,
        tolerance: 0.01,
        compute: |i| -i.reach.aggregate(&i.reach.capped_fy2032).delta,
    },
    Figure {
        key: "project/the-gentle-caps-guarantee-cut-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 1% cap takes off the guarantee written outside the cluster at FY2036 \
                undamped",
        pinned: 107611728.73,
        tolerance: 0.01,
        compute: |i| -i.reach.aggregate(&i.reach.gentle_cap_fy2036).guarantee_delta,
    },
    Figure {
        key: "project/the-gentle-caps-total-state-support-gain-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it *adds* to total state support there \u{2014} the disagreement #444 \
                was opened for, cheaper on the headline and dearer in aggregate",
        pinned: 10287443.63,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.gentle_cap_fy2036).delta,
    },
    Figure {
        key: "project/the-rolling-counts-guarantee-cut-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a rolling pupil count takes off the guarantee written outside the cluster",
        pinned: 14740751.65,
        tolerance: 0.01,
        compute: |i| -i.reach.aggregate(&i.reach.rolling_count).guarantee_delta,
    },
    Figure {
        key: "project/the-rolling-counts-total-state-support-gain-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it adds to total state support there \u{2014} four and a half times \
                the guarantee it cut, in the opposite direction",
        pinned: 66202848.00,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.rolling_count).delta,
    },
    Figure {
        key: "project/the-mirror-inside-h-guarantee-cut-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What `[M]` mirrored inside `[H]` takes off the guarantee written outside the \
                cluster",
        pinned: 70536484.89,
        tolerance: 0.01,
        compute: |i| -i.reach.aggregate(&i.reach.mirror_inside).guarantee_delta,
    },
    Figure {
        key: "project/the-mirror-inside-h-total-state-support-gain-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it adds to total state support there \u{2014} the third rule whose two \
                axes disagree in sign",
        pinned: 62189117.28,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.mirror_inside).delta,
    },
    Figure {
        key: "project/the-mirror-beside-guarantee-written-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What `[M]` mirrored beside `[L]`, `[M]` and `[O]` moves the guarantee written \
                outside the cluster by: nothing, because it is paid outside every floor",
        pinned: 0.0,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.mirror_beside).guarantee_delta,
    },
    Figure {
        key: "project/the-mirror-beside-total-state-support-gain-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it adds to total state support there \u{2014} the dearest rule priced, \
                and the one the guarantee column cannot see at all",
        pinned: 135300935.56,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.mirror_beside).delta,
    },
    Figure {
        key: "project/the-dated-phase-downs-guarantee-written-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a dated phase-down moves the guarantee written outside the cluster by",
        pinned: 0.0,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.dated_phase_down).guarantee_delta,
    },
    Figure {
        key: "project/the-dated-phase-downs-total-state-support-outside-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And total state support \u{2014} also nothing: the shape keyed to the floor \
                reaches nobody outside the cluster, which is the origin of the plane",
        pinned: 0.0,
        tolerance: 0.01,
        compute: |i| i.reach.aggregate(&i.reach.dated_phase_down).delta,
    },
    Figure {
        key: "project/the-mirror-beside-per-pupil-in-the-wealthiest-fifth",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same mirror written beside `[L]`, `[M]` and `[O]`: what it delivers per pupil \
                to the wealthiest fifth \u{2014} the one shape with no gradient",
        pinned: 96.88,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .fifth(
                    &i.reach.mirror_beside,
                    project::anchor_incidence::Axis::Valuation,
                    5,
                )
                .per_pupil()
        },
    },
    // The FY2032 aid band, which two nodes state and three paragraphs carry. It is the shape the
    // whole mechanism was built for and it had no key: `scenario/guarantee-phase-out` says of its
    // own guarantee count that it "is the one figure on this node that no test pinned", having
    // already been corrected once from a wrong number nobody caught. The band beside it was in
    // exactly the same position.
    // What `report::forecast` holds per pupil when it substitutes a projected count, measured
    // rather than argued: the band above is the linear run, and these are the same run with the
    // two terms R.C. 3317.011 and R.C. 3317.017 say are not constant in the count recomputed at
    // it. The signs live in the keys, because `figures::Unit` has no sign and prose writes a
    // magnitude beside a word.
    Figure {
        key: "project/fy2032-aid-the-linear-projection-overstates",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the linear projection pays above the run with base cost per pupil and \
                local capacity per pupil recomputed at the projected count, FY2032",
        pinned: 31_675_951.207_2,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032.realized_aid - i.forecasts.fy2032_two_terms_recomputed.realized_aid,
    },
    Figure {
        key: "project/fy2032-linearity-base-cost-term",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What recomputing base cost per pupil alone adds to projected FY2032 aid \u{2014} \
                the staffing floors not following a roll down",
        pinned: 11_254_806.448_6,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032_base_cost_recomputed.realized_aid - i.forecasts.fy2032.realized_aid,
    },
    Figure {
        key: "project/fy2032-linearity-capacity-term",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What recomputing local capacity per pupil alone takes off projected FY2032 aid \
                \u{2014} a wealth charge over a shrinking denominator",
        pinned: 40_995_630.932_4,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032.realized_aid - i.forecasts.fy2032_capacity_recomputed.realized_aid,
    },
    Figure {
        key: "project/fy2032-linearity-against-the-enrollment-effect",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The linearity correction as a share of the enrollment effect the FY2032 forecast \
                reports \u{2014} the comparison that decides whether the approximation is fine",
        pinned: 0.658_639_331_4,
        tolerance: 1e-9,
        compute: |i| {
            (i.forecasts.fy2032.realized_aid - i.forecasts.fy2032_two_terms_recomputed.realized_aid)
                / (i.forecasts.observed_realized_aid - i.forecasts.fy2032.realized_aid)
        },
    },
    Figure {
        key: "project/fy2032-aid-two-terms-recomputed-low",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The low end of the FY2032 aid band with both per-pupil terms recomputed at the \
                projected count",
        pinned: 6_853_439_138.804_0,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032_two_terms_recomputed.low,
    },
    Figure {
        key: "project/fy2032-aid-two-terms-recomputed-high",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the high end, which moves further than the low one because a district \
                projected to grow reverses every sign",
        pinned: 7_739_639_450.055_0,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032_two_terms_recomputed.high,
    },
    Figure {
        key: "project/districts-on-formula-fy2032",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the guarantee does not pay at FY2032 enrollment \u{2014} the population \
                the linearity correction reaches, and it reaches all of them",
        pinned: 297.0,
        tolerance: 0.0,
        compute: |i| i.forecasts.fy2032_movements.iter().filter(|m| !m.on_guarantee).count() as f64,
    },
    Figure {
        key: "project/districts-the-linear-projection-overstates",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the linear projection pays more than the recomputed one at FY2032",
        pinned: 233.0,
        tolerance: 0.0,
        compute: |i| {
            i.forecasts
                .fy2032_movements
                .iter()
                .filter(|m| m.restated - m.linear < -1.0)
                .count() as f64
        },
    },
    Figure {
        key: "project/districts-the-linear-projection-understates",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And the ones it pays less \u{2014} where the wedge opens faster than the \
                denominator shrinks, or the district is projected to grow",
        pinned: 65.0,
        tolerance: 0.0,
        compute: |i| {
            i.forecasts
                .fy2032_movements
                .iter()
                .filter(|m| m.restated - m.linear > 1.0)
                .count() as f64
        },
    },
    Figure {
        key: "project/districts-the-correction-sends-onto-the-guarantee",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts on formula under the linear FY2032 projection and on the guarantee \
                under the recomputed one",
        pinned: 15.0,
        tolerance: 0.0,
        compute: |i| {
            i.forecasts
                .fy2032_movements
                .iter()
                .filter(|m| !m.on_guarantee && m.on_guarantee_restated)
                .count() as f64
        },
    },
    Figure {
        key: "project/fy2032-aid-current-law",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Total realized state aid at FY2032 enrollment under current law, central estimate",
        pinned: 7_233_134_576.709_7,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032.realized_aid,
    },
    Figure {
        key: "project/fy2032-aid-current-law-low",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The low end of the FY2032 current-law aid band, from the enrollment \
                projection interval",
        pinned: 6_957_859_359.941_2,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032.low,
    },
    Figure {
        key: "project/fy2032-aid-current-law-high",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The high end of the FY2032 current-law aid band \u{2014} asymmetric against \
                the low end because the interval is multiplicative, which is why the corpus \
                writes the half-width. Widened when `HORIZON_EXPONENT` was fitted",
        pinned: 7_581_865_913.570_1,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032.high,
    },
    Figure {
        key: "project/fy2032-aid-guarantee-removed",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Total realized state aid at FY2032 enrollment with the guarantee removed, \
                central estimate",
        pinned: 6_301_076_001.003_5,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032_guarantee_removed.realized_aid,
    },
    Figure {
        key: "project/fy2032-aid-guarantee-removed-low",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The low end of the FY2032 guarantee-removed aid band, which the corpus \
                reports as nearly twice as wide as the current-law one",
        pinned: 5_830_740_283.837_9,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032_guarantee_removed.low,
    },
    Figure {
        key: "project/fy2032-aid-guarantee-removed-high",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The high end of the FY2032 guarantee-removed aid band",
        pinned: 6_809_351_272.337_8,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032_guarantee_removed.high,
    },
    Figure {
        key: "project/districts-on-the-guarantee-fy2032",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the guarantee pays at FY2032 enrollment \u{2014} 294 at FY2027, so \
                eighteen move onto it",
        pinned: 312.0,
        tolerance: 0.0,
        compute: |i| i.forecasts.fy2032.on_guarantee as f64,
    },
    // ---- scenario/guarantee-phase-out, restated against the model that contains `[K]` ---------
    //
    // The node's savings tables were written when `[K]` was not modelled, and they carried NO
    // `figures:` entries — so the whole restatement below rotted invisibly while every gate stayed
    // green. That is the #120 shape with nothing at all on the crate side, which is why the deltas
    // are bound here and not only the levels.
    //
    // Signs: the manifest cannot hold a negative, because `corpusFigures.ts`'s numeral regex
    // captures none. Each of these is a magnitude with the direction in the key, the convention
    // `fund-the-plan-run-cut` set, and the signs are pinned in
    // `crates/project/tests/what_retiring_the_guarantee_actually_saves.rs`.
    Figure {
        key: "project/guarantee-removal-saving",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What removing the temporary transitional aid guarantee saves in total state \
                support with Section 265.225 left standing -- a tenth of what the guarantee \
                costs, because `[K]` makes the rest good",
        pinned: 79_813_629.47,
        tolerance: 0.005,
        compute: |i| -i.guarantee.removal.cost(),
    },
    Figure {
        key: "project/guarantee-removal-saving-with-the-backstop-repealed",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same removal with Section 265.225 repealed alongside, which saves what both \
                devices cost",
        pinned: 942_533_256.86,
        tolerance: 0.005,
        compute: |i| -i.guarantee.removal_and_backstop.cost(),
    },
    Figure {
        key: "project/guarantee-half-phase-out-saving",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a half phase-out of the guarantee saves in total state support with \
                Section 265.225 left standing",
        pinned: 70_818_745.25,
        tolerance: 0.005,
        compute: |i| -i.guarantee.half.cost(),
    },
    Figure {
        key: "project/guarantee-half-phase-out-saving-with-the-backstop-repealed",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same half phase-out with Section 265.225 repealed alongside, which reaches 311 \
                districts instead of 167",
        pinned: 503_055_943.17,
        tolerance: 0.005,
        compute: |i| -i.guarantee.half_and_backstop.cost(),
    },
    Figure {
        key: "project/guarantee-rebase-saving",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What rebasing the guarantee's floor to 90% of its FY2020 level saves in total \
                state support with Section 265.225 left standing",
        pinned: 66_211_485.88,
        tolerance: 0.005,
        compute: |i| -i.guarantee.rebase.cost(),
    },
    Figure {
        key: "project/guarantee-rebase-saving-with-the-backstop-repealed",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same rebase of the floor with Section 265.225 repealed alongside",
        pinned: 311_801_221.99,
        tolerance: 0.005,
        compute: |i| -i.guarantee.rebase_and_backstop.cost(),
    },
    // ---- and the third reading of Section 265.225, which the node carried as `[open]` ----------
    //
    // §265.225 could stand and be recomputed against a base that never contained a guarantee. The
    // node refused the reading because `[L1]` is published as one column; `project::transition_base`
    // splits it by joining the department's FY2019 payment report to its FY2021 funding bases, and
    // asserts the identity that licenses the join. These are the figures that reading produces.
    Figure {
        key: "project/guarantee-removal-saving-with-the-backstop-rebased",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same removal with Section 265.225 standing but recomputed against a base with \
                no guarantee inside it -- the middle answer, and 26.9% of what repeal saves",
        pinned: 253_566_561.87,
        tolerance: 0.005,
        compute: |i| -i.guarantee.removal_and_a_guarantee_free_base.cost(),
    },
    Figure {
        key: "project/guarantee-half-phase-out-saving-with-the-backstop-rebased",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same half phase-out against a base with no guarantee inside it",
        pinned: 210_354_185.71,
        tolerance: 0.005,
        compute: |i| -i.guarantee.half_and_a_guarantee_free_base.cost(),
    },
    Figure {
        key: "project/guarantee-rebase-saving-with-the-backstop-rebased",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same rebase of the floor against a base with no guarantee inside it",
        pinned: 148_465_354.04,
        tolerance: 0.005,
        compute: |i| -i.guarantee.rebase_and_a_guarantee_free_base.cost(),
    },
    Figure {
        // The third column is not a blend of the other two: it keeps a range of its own, so which
        // guarantee rule a bill picks still moves the price under it.
        key: "project/guarantee-rules-range-with-the-backstop-rebased",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How far apart the three guarantee rules are when Section 265.225 is recomputed \
                against a guarantee-free base -- against 3.54 gross and 1.21 as enacted",
        pinned: 1.707_917_4,
        tolerance: 0.000_1,
        compute: |i| {
            i.guarantee.removal_and_a_guarantee_free_base.cost()
                / i.guarantee.rebase_and_a_guarantee_free_base.cost()
        },
    },
    Figure {
        // The reading that the third column prices a guarantee retirement, refuted. It is a live
        // amendment to Section 265.225 on its own.
        key: "project/backstop-rebasing-saving-with-the-guarantee-untouched",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What recomputing Section 265.225 against a guarantee-free base saves with the \
                guarantee left entirely alone -- all of it inside `[K]`, none of it foundation aid",
        pinned: 21_274_914.30,
        tolerance: 0.005,
        compute: |i| -i.guarantee.a_guarantee_free_base_alone.cost(),
    },
    Figure {
        key: "project/guarantee-retirement-districts-cut-with-the-backstop-rebased",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts cut when Section 265.225 is recomputed against a guarantee-free base -- \
                short of the 294 the guarantee pays, because 44 are still held whole",
        pinned: 261.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.removal_and_a_guarantee_free_base.losers() as f64,
    },
    Figure {
        key: "project/districts-drawing-a-rebased-transition-supplement",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the supplement pays once the guarantee is removed and its base rebased \
                -- against 294 with the base as published and 144 under current law",
        pinned: 263.0,
        tolerance: 0.0,
        compute: |i| {
            i.guarantee
                .removal_and_a_guarantee_free_base
                .outcomes
                .iter()
                .filter(|outcome| outcome.transition_supplement > 0.005)
                .count() as f64
        },
    },
    Figure {
        // The quantity the whole reading turns on, and the one the department does not publish.
        key: "project/guarantee-inside-the-fy2021-funding-base",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The previous formula's guarantee inside `[L1]`, joined from the FY2019 payment \
                report -- the whole of what FY2019 paid, because the base defaults to line A",
        pinned: 256_985_672.30,
        tolerance: 0.005,
        compute: |i| i.guarantee.guarantee_inside_the_base,
    },
    Figure {
        // The node stated this figure as a *saving* in one field and $87.9m -- a tenth of the
        // guarantee, derived by hand and never computed -- in another. It is neither: it is the
        // fall in foundation aid, and the guarantee is a `max`, so cutting the floor a tenth takes
        // the whole top-up from the districts it pushes off rather than a tenth from everybody.
        key: "project/guarantee-rebase-foundation-fall",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The fall in foundation aid when the guarantee's floor is rebased to 90% -- 28.2% \
                of the guarantee, not the tenth the floor moved",
        pinned: 248_222_592.51,
        tolerance: 0.005,
        compute: |i| -i.guarantee.rebase.foundation_cost(),
    },
    Figure {
        key: "project/guarantee-retirement-absorbed-by-the-backstop",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What `[K]` puts back when the guarantee is removed and Section 265.225 stands -- \
                of the $879.0m taken off foundation aid",
        pinned: 799_140_997.91,
        tolerance: 0.005,
        compute: |i| i.guarantee.retirement.absorbed,
    },
    Figure {
        // The two ratios are the finding. Bound rather than left derivable because the whole
        // defect being corrected here was a table of deltas nothing checked.
        key: "project/guarantee-rules-gross-range",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How far apart the three guarantee rules are on foundation aid -- removal against a \
                rebase to 90%, as a multiple",
        pinned: 3.540_993_664_162_903,
        tolerance: 0.000_1,
        compute: |i| {
            i.guarantee.removal.foundation_cost() / i.guarantee.rebase.foundation_cost()
        },
    },
    Figure {
        key: "project/guarantee-rules-net-range",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "And how far apart they are in what the state actually saves, once the backstop has \
                answered -- the same two rules, as a multiple",
        pinned: 1.205_434_803_481_864,
        tolerance: 0.000_1,
        compute: |i| i.guarantee.removal.cost() / i.guarantee.rebase.cost(),
    },
    Figure {
        key: "project/guarantee-retirement-districts-cut",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose total state support falls when the guarantee is retired and \
                Section 265.225 stands -- of the 294 the guarantee pays, and the same set under \
                all three rules",
        pinned: 167.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.removal.losers() as f64,
    },
    Figure {
        key: "project/guarantee-retirement-districts-unreachable",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts no policy applied to the guarantee alone moves at all -- published as \
                315, which counted only the ones the formula pays and not the 127 the backstop \
                makes whole",
        pinned: 442.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.removal.unmoved() as f64,
    },
    Figure {
        key: "project/guarantee-retirement-districts-cut-with-the-backstop-repealed",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts cut when Section 265.225 goes too -- past the 294 the guarantee pays, \
                because 17 draw `[K]` and were never on the guarantee",
        pinned: 311.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.removal_and_backstop.losers() as f64,
    },
    Figure {
        key: "project/guaranteed-districts-the-backstop-makes-whole",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Guaranteed districts whose cheque does not move when the guarantee is retired -- \
                exactly the ones already drawing `[K]`, which holds them at a total",
        pinned: 127.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.retirement.made_whole as f64,
    },
    Figure {
        // The incidence that inverted. The corpus published East Cleveland City -- $141,623 of
        // valuation per pupil -- as the largest per-pupil loser of a phase-out, and on total state
        // support it loses nothing at all.
        key: "project/guarantee-retirement-largest-per-pupil-loss",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The largest per-pupil fall in total state support when the guarantee is removed, \
                as a magnitude -- West Geauga Local, at $604,523 of valuation per pupil",
        pinned: 796.739_711_9,
        tolerance: 0.005,
        compute: |i| -i.guarantee.retirement.largest_per_pupil_loss.1,
    },
    Figure {
        key: "project/guarantee-retirement-median-loser-valuation",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Median assessed valuation per pupil of the districts a guarantee retirement cuts \
                -- above the statewide median of $248,097, which is the direction the backstop \
                filters the cut in",
        pinned: 318_480.4,
        tolerance: 0.005,
        compute: |i| i.guarantee.retirement.median_loser_valuation,
    },
    Figure {
        key: "project/guarantee-retirement-median-made-whole-valuation",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And of the districts the backstop makes whole, which are the poorer half of the \
                guaranteed population",
        pinned: 257_277.99,
        tolerance: 0.005,
        compute: |i| i.guarantee.retirement.median_made_whole_valuation,
    },
    Figure {
        // The base cost sweep, on total state support. The node's old table was on realized aid at
        // a vintage of the model that has since moved twice, and its `on guarantee` column was
        // wrong on every row.
        //
        // The two moves are independent and run in opposite directions, which is why the
        // foundation column is bound beside this one rather than left to the row's `as_written`.
        // `base_cost_scale` was given the base-cost-denominated categoricals on 2026-08-09, which
        // raised the foundation column and lifted three more districts off the guarantee; `[K]`
        // entered the measure on 2026-09-18, which lowered the total. A figure bound only on the
        // net of the two cannot say that either happened.
        key: "project/base-cost-plus-two-total-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 2% rise in statewide base cost costs in total state support, net of the \
                $5.0m it claws back out of `[K]`",
        pinned: 101_670_377.70,
        tolerance: 0.005,
        compute: |i| i.guarantee.base_cost[0].cost(),
    },
    Figure {
        key: "project/base-cost-plus-five-total-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 5% rise in statewide base cost costs in total state support",
        pinned: 267_111_423.43,
        tolerance: 0.005,
        compute: |i| i.guarantee.base_cost[1].cost(),
    },
    Figure {
        key: "project/base-cost-plus-ten-total-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 10% rise in statewide base cost costs in total state support",
        pinned: 597_262_120.94,
        tolerance: 0.005,
        compute: |i| i.guarantee.base_cost[2].cost(),
    },
    Figure {
        key: "project/base-cost-plus-twenty-total-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 20% rise in statewide base cost costs in total state support",
        pinned: 1_391_843_058.40,
        tolerance: 0.005,
        compute: |i| i.guarantee.base_cost[3].cost(),
    },
    Figure {
        // The foundation-aid half of the same sweep, bound because it is the half that drifted
        // unseen. It moved on 2026-08-09 and no gate could see it: the column was prose with no
        // figure behind it, and the first restatement recorded the movement as the backstop's.
        key: "project/base-cost-plus-two-foundation-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 2% rise in statewide base cost costs in foundation aid, before `[K]` \
                claws any of it back",
        pinned: 106_645_239.28,
        tolerance: 0.005,
        compute: |i| i.guarantee.base_cost[0].foundation_cost(),
    },
    Figure {
        key: "project/base-cost-plus-five-foundation-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 5% rise in statewide base cost costs in foundation aid",
        pinned: 288_057_862.14,
        tolerance: 0.005,
        compute: |i| i.guarantee.base_cost[1].foundation_cost(),
    },
    Figure {
        key: "project/base-cost-plus-ten-foundation-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 10% rise in statewide base cost costs in foundation aid",
        pinned: 639_701_359.86,
        tolerance: 0.005,
        compute: |i| i.guarantee.base_cost[2].foundation_cost(),
    },
    Figure {
        key: "project/base-cost-plus-twenty-foundation-cost",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a 20% rise in statewide base cost costs in foundation aid",
        pinned: 1_443_268_152.36,
        tolerance: 0.005,
        compute: |i| i.guarantee.base_cost[3].foundation_cost(),
    },
    Figure {
        // The four margins #388 asked for. Every one of these is a difference between two runs of
        // `policy::apply`, and the finding is the ORDERING rather than any single number: the
        // margins no district chooses are priced at zero, and the two a board votes on are priced
        // at the statewide average base cost and at half a million dollars.
        key: "project/marginal-pupil-insulated-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose total state support does not move at all when they lose one pupil \
                -- the ones `[K]` holds at a total rather than at a level",
        pinned: 144.0,
        tolerance: 0.0,
        compute: |i| i.margins.districts(project::margin::Response::Insulated),
    },
    Figure {
        key: "project/marginal-pupil-no-foundation-aid-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts that lose no foundation aid whatever when they lose one pupil -- every \
                district the guarantee pays",
        pinned: 294.0,
        tolerance: 0.0,
        compute: |i| i.margins.no_foundation_aid(),
    },
    Figure {
        key: "project/marginal-pupil-guaranteed-median",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What one pupil costs the median guaranteed district drawing no `[K]` -- exactly \
                its transportation aid, because `[J]` is outside the measure the guarantee holds",
        pinned: 503.40,
        tolerance: 0.005,
        compute: |i| {
            i.margins
                .median_marginal(project::margin::Response::TransportationOnly)
        },
    },
    Figure {
        key: "project/marginal-pupil-formula-median",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what one pupil costs the median district on formula, which is seventeen times \
                as much",
        pinned: 8_516.08,
        tolerance: 0.005,
        compute: |i| i.margins.median_marginal(project::margin::Response::Full),
    },
    Figure {
        key: "project/statewide-marginal-share-of-average",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How much of Ohio's per-pupil funding follows a pupil: the state's saving per pupil \
                when every district's roll falls one per cent, over its average per pupil",
        pinned: 0.566_3,
        tolerance: 0.000_05,
        compute: |i| i.margins.statewide.share(),
    },
    Figure {
        key: "project/formula-districts-a-year-from-the-floor",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Formula districts whose own enrollment trend reaches their FY2020 floor inside one \
                year -- the boundary measured in time rather than in dollars",
        pinned: 17.0,
        tolerance: 0.0,
        compute: |i| i.margins.within_a_year(),
    },
    Figure {
        key: "project/wealth-charge-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts a dollar of new assessed valuation actually costs state aid, of 609 -- \
                the rest are held, backstopped, or on the minimum state share",
        pinned: 268.0,
        tolerance: 0.0,
        compute: |i| i.margins.wealth.len() as f64,
    },
    Figure {
        key: "project/wealth-charge-districts-collecting-nothing",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of those, the ones above the twenty-mill floor, where H.B. 920 reduction factors \
                mean the valuation they are charged for yields them no revenue at all",
        pinned: 181.0,
        tolerance: 0.0,
        compute: |i| i.margins.charged_for_nothing(),
    },
    Figure {
        key: "project/wealth-charge-recapture-at-the-twenty-mill-floor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "At the twenty-mill floor the valuation does yield revenue -- and this is the \
                median share of it the state takes back through a lower state share of base cost",
        pinned: 0.632_6,
        tolerance: 0.000_05,
        compute: |i| i.margins.recapture(),
    },
    Figure {
        key: "project/clawback-margin-exposed-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts for which one open-enrollment FTE is worth the whole statewide average \
                base cost -- the guaranteed districts `[I1]` reaches that `[K]` does not backstop",
        pinned: 9.0,
        tolerance: 0.0,
        compute: |i| i.margins.clawback_exposed(),
    },
    Figure {
        key: "project/growth-supplement-cliff-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the pupil at the top of `[M]`'s cliff is worth -- the supplement pays on the \
                whole roll and tests on the increment, so the last pupil before the test passes \
                carries every dollar the others do not",
        pinned: 516_984.45,
        tolerance: 0.005,
        compute: |i| i.margins.steepest_cliff(),
    },
    Figure {
        key: "project/districts-on-the-guarantee-at-two-per-cent-more-base-cost",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the guarantee still pays after a 2% base cost rise, of 294 -- the \
                mechanism by which a large enough increase buys the guarantee back",
        pinned: 269.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.base_cost[0].policy.on_guarantee as f64,
    },
    Figure {
        key: "project/districts-on-the-guarantee-at-five-per-cent-more-base-cost",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the guarantee still pays after a 5% base cost rise, of 294",
        pinned: 243.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.base_cost[1].policy.on_guarantee as f64,
    },
    Figure {
        key: "project/districts-on-the-guarantee-at-ten-per-cent-more-base-cost",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the guarantee still pays after a 10% base cost rise, of 294",
        pinned: 204.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.base_cost[2].policy.on_guarantee as f64,
    },
    Figure {
        key: "project/districts-on-the-guarantee-at-twenty-per-cent-more-base-cost",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the guarantee still pays after a 20% base cost rise, of 294",
        pinned: 153.0,
        tolerance: 0.0,
        compute: |i| i.guarantee.base_cost[3].policy.on_guarantee as f64,
    },
    Figure {
        // The fiscal-note warning, as the two ends of the gradient. Marginal and not average: a
        // difference of two runs over the points between them, which is what the node's fourth
        // column has always been despite reading like an average.
        key: "project/base-cost-first-two-points-per-point",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the first two points of a base cost increase cost the state per point",
        pinned: 50_835_188.85,
        tolerance: 0.005,
        compute: |i| i.guarantee.marginal_per_point(None, 0, 2.0),
    },
    Figure {
        key: "project/base-cost-last-ten-points-per-point",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what the tenth to twentieth points cost per point -- the gradient a fiscal \
                note extrapolating from a small increase misses",
        pinned: 79_458_093.746,
        tolerance: 0.005,
        compute: |i| i.guarantee.marginal_per_point(Some(2), 3, 10.0),
    },
    Figure {
        // The projection leg on the wide measure. The six figures above it are foundation aid and
        // did NOT move when `[K]` entered the model -- `forecast` reported realized aid only, and
        // `[K]` is outside that. Which is the defect: the node's savings table was in total state
        // support and its projection leg was in foundation aid, and the paragraph joining them read
        // as one measure.
        key: "project/fy2032-total-support-current-law",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Total state support at FY2032 enrollment under current law, central estimate -- \
                realized aid, transportation and `[K]` together",
        pinned: 8_020_850_995.576_105,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032.total_state_support,
    },
    Figure {
        key: "project/fy2032-total-support-guarantee-removed",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Total state support at FY2032 with the guarantee removed and Section 265.225 standing",
        pinned: 7_943_354_523.772_846,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032_guarantee_removed.total_state_support,
    },
    Figure {
        key: "project/fy2032-total-support-band-current-law",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Half the width of the FY2032 total-state-support band under current law, as a \
                share of the central estimate -- the state's exposure to enrollment forecast error",
        pinned: 0.042_310_097_1,
        tolerance: 0.000_000_1,
        compute: |i| i.forecasts.fy2032.total_half_width(),
    },
    Figure {
        key: "project/fy2032-total-support-band-guarantee-removed",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The same with the guarantee removed -- NOT wider, because `[K]` is a floor against \
                a fixed FY2021 total and inherits the absorbing the guarantee gives up",
        pinned: 0.041_631_832_2,
        tolerance: 0.000_000_1,
        compute: |i| i.forecasts.fy2032_guarantee_removed.total_half_width(),
    },
    Figure {
        key: "project/fy2032-total-support-band-both-repealed",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And with Section 265.225 repealed beside it, which is where the corpus's claim that \
                retirement nearly doubles the state's exposure actually holds",
        pinned: 0.077_653_791_6,
        tolerance: 0.000_000_1,
        compute: |i| {
            i.forecasts
                .fy2032_guarantee_and_backstop_removed
                .total_half_width()
        },
    },
    Figure {
        key: "project/pooled-coverage-at-one-year",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Share of one-year forecasts the ±1σ band held, over every origin and district the \
                panel admits, origins pooled",
        pinned: 0.644_992_880_9,
        tolerance: 0.000_000_1,
        compute: |i| i.coverage[0].pooled,
    },
    Figure {
        key: "project/pooled-coverage-at-thirteen-years",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The same at thirteen years — the deep end of the pooled line, and the number that \
                looks like a band widening too slowly until the other line is drawn beside it",
        pinned: 0.601_328_903_7,
        tolerance: 0.000_000_1,
        compute: |i| i.coverage[12].pooled,
    },
    Figure {
        key: "project/the-pooled-bands-worst-gap-from-nominal",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The furthest the pooled line falls from the 68.3% a ±1σ band claims, over the \
                thirteen horizons — a maximum along the curve, not a value at any one horizon",
        pinned: 0.089_146_179_4,
        tolerance: 0.000_000_1,
        compute: |i| project::backtest::worst_gap(&i.coverage, |held| held.pooled).1,
    },
    Figure {
        key: "project/cross-district-coverage-at-one-year",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Share of one-year forecasts the same band held once each origin's own mean is \
                removed — the cross-district spread alone, which is the only thing sigma prices",
        pinned: 0.661_366_872_3,
        tolerance: 0.000_000_1,
        compute: |i| i.coverage[0].within_origin,
    },
    Figure {
        key: "project/cross-district-coverage-at-thirteen-years",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The same at thirteen years — above the one-year figure rather than below it, \
                which is what makes the horizon exponent as right at thirteen as at five",
        pinned: 0.694_352_159_5,
        tolerance: 0.000_000_1,
        compute: |i| i.coverage[12].within_origin,
    },
    Figure {
        key: "project/the-cross-district-bands-worst-gap-from-nominal",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The furthest the cross-district line falls from 68.3% over the thirteen horizons \
                — the number the flat line is drawn to state, and it is a maximum over all of it",
        pinned: 0.030_289_036_5,
        tolerance: 0.000_000_1,
        compute: |i| project::backtest::worst_gap(&i.coverage, |held| held.within_origin).1,
    },
    Figure {
        key: "project/the-mean-district-bias-at-one-year-negative",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The mean district\u{2019}s bias at one year, as a log error \u{2014} negative, so \
                the method starts by under-forecasting, which is the opposite of what it does at \
                every horizon past four",
        pinned: 0.007_065_951_5,
        tolerance: 0.000_000_1,
        compute: |i| i.bias[0].across_it.mean_district.abs(),
    },
    Figure {
        key: "project/the-total-bias-at-one-year-negative",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "And the state total\u{2019}s at one year \u{2014} negative too, and smaller: the \
                same forecasts summed by size rather than averaged over districts",
        pinned: 0.005_205_198_2,
        tolerance: 0.000_000_1,
        compute: |i| i.bias[0].across_it.total.abs(),
    },
    Figure {
        key: "project/the-mean-district-bias-at-six-years-before-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The mean district\u{2019}s bias six years out, over forecasts targeting FY2020 or \
                earlier \u{2014} the horizon this node\u{2019}s own FY2032 leg runs to, which is \
                why an interior point of the curve is pinned at all",
        pinned: 0.011_719_671_0,
        tolerance: 0.000_000_1,
        compute: |i| {
            i.bias[5]
                .before_the_closure
                .expect("six years is inside the pre-closure panel")
                .mean_district
        },
    },
    Figure {
        key: "project/the-total-bias-at-six-years-before-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "And the state total\u{2019}s at the same six years \u{2014} a third of the mean \
                district\u{2019}s, which is the whole argument for publishing both rather than \
                one figure a reader would apply to either",
        pinned: 0.003_619_971_9,
        tolerance: 0.000_000_1,
        compute: |i| {
            i.bias[5]
                .before_the_closure
                .expect("six years is inside the pre-closure panel")
                .total
        },
    },
    Figure {
        key: "project/the-mean-district-bias-at-six-years-across-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The mean district\u{2019}s bias at the same six years over every scored forecast, \
                the closures included \u{2014} twice the pre-closure figure at the identical \
                horizon, so the two sit beside each other wherever one of them is stated",
        pinned: 0.023_698_527_7,
        tolerance: 0.000_000_1,
        compute: |i| i.bias[5].across_it.mean_district,
    },
    Figure {
        key: "project/the-mean-district-bias-at-nine-years-before-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The mean district\u{2019}s bias at nine years over forecasts targeting FY2020 or \
                earlier \u{2014} positive, and the deep end of the only line the panel can draw \
                without a school closure in it",
        pinned: 0.027_197_816_0,
        tolerance: 0.000_000_1,
        compute: |i| {
            i.bias[8]
                .before_the_closure
                .expect("nine years is inside the pre-closure panel")
                .mean_district
        },
    },
    Figure {
        key: "project/the-worst-mean-district-bias-before-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The furthest that line ever sits from zero, over the nine horizons \u{2014} a \
                maximum along the curve, and it falls at the deep end because the bias never \
                comes back",
        pinned: 0.027_197_816_0,
        tolerance: 0.000_000_1,
        compute: |i| {
            project::backtest::worst_drift(&i.bias, |d| {
                d.before_the_closure.map(|b| b.mean_district)
            })
            .1
            .abs()
        },
    },
    Figure {
        key: "project/the-total-bias-at-nine-years-before-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The state total\u{2019}s bias at nine years on the same forecasts \u{2014} well \
                under the mean district\u{2019}s, which is why a correction sized on one of them \
                is wrong for the other",
        pinned: 0.017_139_865_0,
        tolerance: 0.000_000_1,
        compute: |i| {
            i.bias[8]
                .before_the_closure
                .expect("nine years is inside the pre-closure panel")
                .total
        },
    },
    Figure {
        key: "project/the-worst-total-bias-before-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "And the furthest the total\u{2019}s line sits from zero over those nine horizons, \
                which is at the deep end as well \u{2014} but it crosses zero a year later than \
                the mean district does, at five rather than four",
        pinned: 0.017_139_865_0,
        tolerance: 0.000_000_1,
        compute: |i| {
            project::backtest::worst_drift(&i.bias, |d| d.before_the_closure.map(|b| b.total))
                .1
                .abs()
        },
    },
    Figure {
        key: "project/the-mean-district-bias-at-thirteen-years",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The mean district\u{2019}s bias at thirteen years over every scored forecast, the \
                closures included \u{2014} nearly three times what the same line reaches at the \
                deepest horizon the panel answers for without them",
        pinned: 0.073_392_538_5,
        tolerance: 0.000_000_1,
        compute: |i| i.bias[12].across_it.mean_district,
    },
    Figure {
        key: "project/the-worst-mean-district-bias-across-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The furthest that line sits from zero over the thirteen horizons \u{2014} the \
                same maximum-along-the-curve the coverage lines carry, and again at the deep end",
        pinned: 0.073_392_538_5,
        tolerance: 0.000_000_1,
        compute: |i| {
            project::backtest::worst_drift(&i.bias, |d| Some(d.across_it.mean_district))
                .1
                .abs()
        },
    },
    Figure {
        key: "project/the-total-bias-at-thirteen-years",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The state total\u{2019}s bias at thirteen years \u{2014} the number a correction \
                to the published statewide projection would have to be sized on, and it is not \
                the one above it",
        pinned: 0.056_931_577_1,
        tolerance: 0.000_000_1,
        compute: |i| i.bias[12].across_it.total,
    },
    Figure {
        key: "project/the-worst-total-bias-across-the-closure",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "And the furthest the total\u{2019}s line sits from zero across the thirteen \
                horizons, which is the last of the four ends that is also a worst \u{2014} all \
                four lines run away from zero and none of them turns back",
        pinned: 0.056_931_577_1,
        tolerance: 0.000_000_1,
        compute: |i| {
            project::backtest::worst_drift(&i.bias, |d| Some(d.across_it.total))
                .1
                .abs()
        },
    },
    Figure {
        key: "project/fy2032-backstop-guarantee-removed",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "`[K]` at FY2032 enrollment with the guarantee removed, against $63.6m at FY2027 \
                -- the state's exposure arriving somewhere else rather than going away",
        pinned: 926_812_049.920_604,
        tolerance: 0.01,
        compute: |i| i.forecasts.fy2032_guarantee_removed.transition_supplement,
    },
    // `formula-component/fsfp-formula-transition-supplement`. The second hold-harmless, and the
    // node's point is that it is not nested inside the first.
    Figure {
        key: "project/transition-supplement-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Line [K], the formula transition supplement, statewide",
        pinned: 63_578_629.47,
        tolerance: 0.01,
        compute: |i| i.panel.iter().map(|r| r.transition.transition_supplement).sum(),
    },
    Figure {
        key: "project/transition-supplement-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts line [K] pays",
        pinned: 144.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| r.transition.transition_supplement > 0.0)
                .count() as f64
        },
    },
    Figure {
        // The definition is in the key, per the convention #171 recorded: this is the subset that
        // draws the second hold-harmless while drawing nothing from the first, and a figure of 144
        // bound to "17 of the 144" would be the check passing on a definition nobody wrote down.
        key: "project/transition-supplement-districts-off-the-guarantee",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts drawing line [K] that the guarantee does not pay -- the two \
                hold-harmlesses are not nested",
        pinned: 17.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| r.transition.transition_supplement > 0.0 && !r.on_guarantee())
                .count() as f64
        },
    },
    Figure {
        // The panel's population, said so in the key. The department's 611-row count is 440, and
        // the two figures are both right about different populations -- which is the seam
        // `crates/project/tests/the_population_the_panel_speaks_for.rs` exists to hold open.
        key: "project/panel-districts-under-the-transportation-floor",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts of the 609-row panel whose base cost state share sits below the 50% \
                transportation minimum -- the department's 611-row count is 440",
        pinned: 438.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| r.state_share_fraction() < 0.5)
                .count() as f64
        },
    },
    Figure {
        key: "project/districts-on-the-transportation-guarantee",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts held harmless by transportation's own guarantee -- R.C. 3317.019(A)(2), \
                on the same FY2020 base as the guarantee itself and not on the FY2021 its column \
                is headed",
        pinned: 38.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| r.transportation.guarantee > 0.0)
                .count() as f64
        },
    },
    // `parameter/guarantee-funding-base`. Column [H2], which is both the floor under the guarantee
    // and the origin the phase-in interpolates from.
    Figure {
        // **Positive**, not merely present. All 609 rows carry a figure; one of them is negative,
        // and the sentence this binds is about the 608 that are not. Naming that in the key is the
        // convention #171 arrived at after a count bound cleanly to a number meaning something else.
        key: "project/districts-with-a-positive-guarantee-funding-base",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose published [H2] guarantee funding base is above zero",
        pinned: 608.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| r.transition.funding_base > 0.0)
                .count() as f64
        },
    },
    Figure {
        key: "project/districts-off-the-guarantee-with-a-positive-funding-base",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the guarantee does not pay that carry a positive [H2] anyway -- being \
                held at the floor is not what reveals the figure",
        pinned: 314.0,
        tolerance: 0.0,
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| !r.on_guarantee() && r.transition.funding_base > 0.0)
                .count() as f64
        },
    },
    Figure {
        // A magnitude with the direction in the key, per the convention #171 recorded: the corpus
        // writes this as `-$40,179.23` and the numeral reader cannot see the sign.
        key: "project/largest-negative-guarantee-funding-base",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "How far below zero the one negative [H2] sits -- Richmond Heights Local, where the \
                FY2020 deductions R.C. 3317.02(N)(1)(b) subtracts exceeded the funding",
        pinned: 40_179.23,
        tolerance: 0.01,
        compute: |i| {
            -i.panel
                .iter()
                .map(|r| r.transition.funding_base)
                .fold(f64::INFINITY, f64::min)
        },
    },
    Figure {
        key: "project/guaranteed-districts-aggregate-funding-base",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The [H2] base summed over the districts the guarantee pays -- what Ohio is \
                committed to for them regardless of what the formula computes",
        pinned: 3_032_797_430.41,
        tolerance: 0.01,
        compute: |i| on_the_guarantee(i).iter().map(|r| r.transition.funding_base).sum(),
    },
    Figure {
        key: "project/guaranteed-districts-formula-amount",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the formula computes for those same districts -- the quantity the base is \
                compared against and found larger than",
        pinned: 2_150_812_372.08,
        tolerance: 0.01,
        compute: |i| {
            on_the_guarantee(i)
                .iter()
                .map(|r| r.core_foundation_funding)
                .sum()
        },
    },
    Figure {
        key: "project/guaranteed-districts-formula-share-of-base",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The formula amount as a share of the base, over the guaranteed districts -- 70.9%, \
                where the node published 71.0% from dividing the two rounded billions",
        pinned: 0.7092,
        tolerance: 0.00005,
        compute: |i| {
            let base: f64 = on_the_guarantee(i).iter().map(|r| r.transition.funding_base).sum();
            on_the_guarantee(i)
                .iter()
                .map(|r| r.core_foundation_funding)
                .sum::<f64>()
                / base
        },
    },
    // `formula-component/fsfp-special-education-weights`. The distribution runs against the
    // weights: the category carrying the most money is not the one carrying the most pupils.
    Figure {
        key: "project/special-education-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Special education aid statewide, the second-largest categorical",
        pinned: 722_177_050.74,
        tolerance: 0.01,
        compute: |i| i.panel.iter().map(|r| r.special_education.total()).sum(),
    },
    Figure {
        key: "project/special-education-category-six-share-of-pupils",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Category 6's share of special education pupils -- few pupils at the highest weight",
        pinned: 0.1508,
        tolerance: 0.00005,
        compute: |i| special_education_shares(i, 6).0,
    },
    Figure {
        key: "project/special-education-category-six-share-of-money",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Category 6's share of special education money, against a sixth of the pupils",
        pinned: 0.4810,
        tolerance: 0.00005,
        compute: |i| special_education_shares(i, 6).1,
    },
    Figure {
        key: "project/special-education-category-two-share-of-pupils",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Category 2's share of special education pupils -- the opposite shape, many pupils \
                at a low weight",
        pinned: 0.6500,
        tolerance: 0.00005,
        compute: |i| special_education_shares(i, 2).0,
    },
    Figure {
        key: "project/special-education-category-two-share-of-money",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Category 2's share of special education money",
        pinned: 0.3385,
        tolerance: 0.00005,
        compute: |i| special_education_shares(i, 2).1,
    },
    Figure {
        key: "project/special-education-categories-two-and-six-share-of-money",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What the two together are of the program, by money -- the pair is 82% of the \
                spending and 80% of the pupils, which is why the sentence has to say which",
        pinned: 0.8195,
        tolerance: 0.00005,
        compute: |i| special_education_shares(i, 2).1 + special_education_shares(i, 6).1,
    },
    Figure {
        key: "project/special-education-category-four-pupils",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Category 4 pupils statewide, the smallest of the six",
        pinned: 1_060.0,
        tolerance: 0.0,
        compute: |i| special_education_totals(i).0[3].round(),
    },
    Figure {
        key: "project/special-education-category-four-aid",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What Category 4 generates statewide",
        pinned: 5_675_479.07,
        tolerance: 0.01,
        compute: |i| special_education_totals(i).1[3],
    },
    // `formula-component/fsfp-career-technical-weights`. Mechanically special education's shape,
    // and the difference is entirely the multiplicand.
    Figure {
        key: "project/career-technical-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Career-technical aid statewide, the five categories plus associated services",
        pinned: 53_875_678.32,
        tolerance: 0.01,
        compute: |i| i.panel.iter().map(|r| r.career_technical.total()).sum(),
    },
    Figure {
        key: "project/career-technical-associated-services",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The sixth weight, applied to total FTE rather than to any category -- services \
                rather than instruction",
        pinned: 3_234_233.67,
        tolerance: 0.01,
        compute: |i| {
            i.panel
                .iter()
                .map(|r| r.career_technical.associated_services)
                .sum()
        },
    },
    Figure {
        key: "project/career-technical-base-cost-premium",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far the career-technical base cost per pupil sits above the statewide average \
                the other weighted categoricals multiply -- a CTE pupil starts higher before any \
                weight is applied",
        pinned: 0.1958,
        tolerance: 0.00005,
        compute: |_| {
            project::panel::CTE_BASE_COST_PER_PUPIL / project::panel::AVERAGE_BASE_COST_PER_PUPIL
                - 1.0
        },
    },

    // The eleven statutory multiples, which two nodes state and a test checks against the Revised
    // Code. Bound as figures rather than left to that test alone because the test compares the
    // crate against `ohio-laws`, and this compares the *corpus* against the crate: an edit to
    // either constant array reddens every sentence that quotes it, which is the whole mechanism.
    Figure {
        key: "project/special-education-weight-category-one",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory special education weight on Category one, R.C. 3317.013(A)",
        pinned: 0.2435,
        tolerance: 0.0,
        compute: |_| project::panel::SPECIAL_EDUCATION_WEIGHTS[0],
    },
    Figure {
        key: "project/special-education-weight-category-two",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory special education weight on Category two, R.C. 3317.013(A)",
        pinned: 0.6179,
        tolerance: 0.0,
        compute: |_| project::panel::SPECIAL_EDUCATION_WEIGHTS[1],
    },
    Figure {
        key: "project/special-education-weight-category-three",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory special education weight on Category three, R.C. 3317.013(A)",
        pinned: 1.4845,
        tolerance: 0.0,
        compute: |_| project::panel::SPECIAL_EDUCATION_WEIGHTS[2],
    },
    Figure {
        key: "project/special-education-weight-category-four",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory special education weight on Category four, R.C. 3317.013(A)",
        pinned: 1.9812,
        tolerance: 0.0,
        compute: |_| project::panel::SPECIAL_EDUCATION_WEIGHTS[3],
    },
    Figure {
        key: "project/special-education-weight-category-five",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory special education weight on Category five, R.C. 3317.013(A)",
        pinned: 2.6830,
        tolerance: 0.0,
        compute: |_| project::panel::SPECIAL_EDUCATION_WEIGHTS[4],
    },
    Figure {
        key: "project/special-education-weight-category-six",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory special education weight on Category six, R.C. 3317.013(A)",
        pinned: 3.9554,
        tolerance: 0.0,
        compute: |_| project::panel::SPECIAL_EDUCATION_WEIGHTS[5],
    },
    Figure {
        key: "project/career-technical-weight-category-one",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory career-technical weight on Category one, R.C. 3317.014(A)",
        pinned: 0.6230,
        tolerance: 0.0,
        compute: |_| project::panel::CTE_WEIGHTS[0],
    },
    Figure {
        key: "project/career-technical-weight-category-two",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory career-technical weight on Category two, R.C. 3317.014(A)",
        pinned: 0.5905,
        tolerance: 0.0,
        compute: |_| project::panel::CTE_WEIGHTS[1],
    },
    Figure {
        key: "project/career-technical-weight-category-three",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory career-technical weight on Category three, R.C. 3317.014(A)",
        pinned: 0.2154,
        tolerance: 0.0,
        compute: |_| project::panel::CTE_WEIGHTS[2],
    },
    Figure {
        key: "project/career-technical-weight-category-four",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory career-technical weight on Category four, R.C. 3317.014(A)",
        pinned: 0.1830,
        tolerance: 0.0,
        compute: |_| project::panel::CTE_WEIGHTS[3],
    },
    Figure {
        key: "project/career-technical-weight-category-five",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The statutory career-technical weight on Category five, R.C. 3317.014(A)",
        pinned: 0.1570,
        tolerance: 0.0,
        compute: |_| project::panel::CTE_WEIGHTS[4],
    },
    // --- The Toledo–Perrysburg cross-section, FY2025 ------------------------------------
    Figure {
        key: "dispersion/toledo-operating-per-headcount-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Toledo operating spending per headcount pupil, FY2025",
        pinned: 20_804.57,
        tolerance: 0.01,
        compute: |i| i.toledo.operating(),
    },
    Figure {
        key: "dispersion/perrysburg-operating-per-headcount-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Perrysburg operating spending per headcount pupil, FY2025",
        pinned: 14_632.16,
        tolerance: 0.01,
        compute: |i| i.perrysburg.operating(),
    },
    Figure {
        key: "dispersion/median-operating-per-headcount-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Median operating spending per headcount pupil, over the 607 districts rated",
        pinned: 16_289.44,
        tolerance: 0.01,
        compute: |i| i.median_operating_per_pupil,
    },
    Figure {
        key: "dispersion/toledo-perrysburg-operating-gap",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "What Toledo spends per pupil over Perrysburg, FY2025",
        pinned: 6_172.41,
        tolerance: 0.01,
        compute: |i| i.toledo.operating() - i.perrysburg.operating(),
    },
    Figure {
        key: "dispersion/toledo-instruction-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Instruction as a share of Toledo operating spending, FY2025",
        pinned: 0.512_640_251_6,
        tolerance: 0.000_001,
        compute: |i| i.toledo.share(|f| f.instruction),
    },
    Figure {
        key: "dispersion/perrysburg-instruction-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Instruction as a share of Perrysburg operating spending, FY2025",
        pinned: 0.626_336_098,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.share(|f| f.instruction),
    },
    Figure {
        key: "dispersion/toledo-classroom-instruction-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Classroom instruction as a share of Toledo operating spending, FY2025",
        pinned: 0.634_294_772_7,
        tolerance: 0.000_001,
        compute: |i| i.toledo.share(|f| f.classroom_instruction),
    },
    Figure {
        key: "dispersion/perrysburg-classroom-instruction-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Classroom instruction as a share of Perrysburg operating spending, FY2025",
        pinned: 0.731_052_011_5,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.share(|f| f.classroom_instruction),
    },
    Figure {
        key: "dispersion/toledo-operations-maintenance-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Operations and maintenance as a share of Toledo operating spending, FY2025",
        pinned: 0.147_772_821_1,
        tolerance: 0.000_001,
        compute: |i| i.toledo.share(|f| f.operations_maintenance),
    },
    Figure {
        key: "dispersion/perrysburg-operations-maintenance-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Operations and maintenance as a share of Perrysburg operating spending, FY2025",
        pinned: 0.077_453_363,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.share(|f| f.operations_maintenance),
    },
    Figure {
        key: "dispersion/toledo-school-admin-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Building administration as a share of Toledo operating spending, FY2025",
        pinned: 0.085_123_124_39,
        tolerance: 0.000_001,
        compute: |i| i.toledo.share(|f| f.school_admin),
    },
    Figure {
        key: "dispersion/perrysburg-school-admin-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Building administration as a share of Perrysburg operating spending, FY2025",
        pinned: 0.048_491_815_29,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.share(|f| f.school_admin),
    },
    Figure {
        key: "dispersion/toledo-pupil-support-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Student support as a share of Toledo operating spending, FY2025",
        pinned: 0.081_496_998_02,
        tolerance: 0.000_001,
        compute: |i| i.toledo.share(|f| f.pupil_support),
    },
    Figure {
        key: "dispersion/perrysburg-pupil-support-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Student support as a share of Perrysburg operating spending, FY2025",
        pinned: 0.084_976_517_48,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.share(|f| f.pupil_support),
    },
    Figure {
        key: "dispersion/perrysburg-pupil-transportation-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Pupil transportation as a share of Perrysburg operating spending, FY2025",
        pinned: 0.033_671_036_95,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.share(|f| f.pupil_transportation),
    },

    // --- The same two districts on the 2024-25 report card -------------------------------
    Figure {
        key: "dispersion/toledo-operating-expenditure",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Toledo total operating expenditure, FY2025",
        pinned: 440_219_539.58,
        tolerance: 0.01,
        compute: |i| i.toledo.card(|c| c.operating_expenditure),
    },
    Figure {
        key: "dispersion/toledo-per-equivalent-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Toledo operating spending per equivalent pupil, as the report card prints it",
        pinned: 14_312.0,
        tolerance: 0.01,
        compute: |i| i.toledo.card(|c| c.per_equivalent_pupil),
    },
    Figure {
        key: "dispersion/toledo-enrolled-adm",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Toledo enrolled ADM, FY2025, a headcount and not a whole number of pupils",
        pinned: 21_159.753_2,
        tolerance: 0.000_001,
        compute: |i| i.toledo.card(|c| c.unweighted_adm),
    },
    Figure {
        key: "dispersion/toledo-weighted-adm",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Toledo weighted ADM, FY2025, as the report card publishes it",
        pinned: 30_758.0,
        tolerance: 0.0,
        compute: |i| i.toledo.card(|c| c.weighted_adm),
    },
    Figure {
        key: "dispersion/toledo-weight-ratio",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Toledo weighted ADM over its headcount, FY2025",
        pinned: 1.453_608_637,
        tolerance: 0.000_001,
        compute: |i| i.toledo.card(|c| c.weighted_adm) / i.toledo.card(|c| c.unweighted_adm),
    },
    Figure {
        key: "dispersion/toledo-performance-index",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Toledo Performance Index, 2024-25",
        pinned: 60.4,
        tolerance: 0.000_001,
        compute: |i| i.toledo.card(|c| c.performance_index),
    },
    Figure {
        key: "dispersion/toledo-performance-index-prior",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Toledo Performance Index, 2023-24",
        pinned: 57.9,
        tolerance: 0.000_001,
        compute: |i| i.toledo.card(|c| c.performance_index_prior),
    },
    Figure {
        key: "dispersion/toledo-performance-index-earliest",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Toledo Performance Index, 2022-23",
        pinned: 58.8,
        tolerance: 0.000_001,
        compute: |i| i.toledo.card(|c| c.performance_index_earliest),
    },
    Figure {
        key: "dispersion/toledo-economically-disadvantaged-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Toledo: Share of pupils economically disadvantaged, 2024-25",
        pinned: 0.989,
        tolerance: 0.000_001,
        compute: |i| i.toledo.card(|c| c.economically_disadvantaged) / 100.0,
    },
    Figure {
        key: "dispersion/toledo-students-with-disabilities-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Toledo: Share of pupils with a disability, 2024-25",
        pinned: 0.219,
        tolerance: 0.000_001,
        compute: |i| i.toledo.card(|c| c.students_with_disabilities) / 100.0,
    },
    Figure {
        key: "dispersion/toledo-english-learner-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Toledo: Share of pupils who are English learners, 2024-25",
        pinned: 0.024,
        tolerance: 0.000_001,
        compute: |i| i.toledo.card(|c| c.english_learner) / 100.0,
    },
    Figure {
        key: "dispersion/perrysburg-operating-expenditure",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Perrysburg total operating expenditure, FY2025",
        pinned: 79_735_653.02,
        tolerance: 0.01,
        compute: |i| i.perrysburg.card(|c| c.operating_expenditure),
    },
    Figure {
        key: "dispersion/perrysburg-per-equivalent-pupil",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "Perrysburg operating spending per equivalent pupil, as the report card prints it",
        pinned: 12_392.0,
        tolerance: 0.01,
        compute: |i| i.perrysburg.card(|c| c.per_equivalent_pupil),
    },
    Figure {
        key: "dispersion/perrysburg-enrolled-adm",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Perrysburg enrolled ADM, FY2025, a headcount and not a whole number of pupils",
        pinned: 5_449.342_8,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.unweighted_adm),
    },
    Figure {
        key: "dispersion/perrysburg-weighted-adm",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Perrysburg weighted ADM, FY2025, as the report card publishes it",
        pinned: 6_435.0,
        tolerance: 0.0,
        compute: |i| i.perrysburg.card(|c| c.weighted_adm),
    },
    Figure {
        key: "dispersion/perrysburg-weight-ratio",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Perrysburg weighted ADM over its headcount, FY2025",
        pinned: 1.180_876_343,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.weighted_adm) / i.perrysburg.card(|c| c.unweighted_adm),
    },
    Figure {
        key: "dispersion/perrysburg-performance-index",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Perrysburg Performance Index, 2024-25",
        pinned: 103.5,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.performance_index),
    },
    Figure {
        key: "dispersion/perrysburg-performance-index-prior",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Perrysburg Performance Index, 2023-24",
        pinned: 102.8,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.performance_index_prior),
    },
    Figure {
        key: "dispersion/perrysburg-performance-index-earliest",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "Perrysburg Performance Index, 2022-23",
        pinned: 102.7,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.performance_index_earliest),
    },
    Figure {
        key: "dispersion/perrysburg-economically-disadvantaged-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Perrysburg: Share of pupils economically disadvantaged, 2024-25",
        pinned: 0.138,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.economically_disadvantaged) / 100.0,
    },
    Figure {
        key: "dispersion/perrysburg-students-with-disabilities-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Perrysburg: Share of pupils with a disability, 2024-25",
        pinned: 0.113,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.students_with_disabilities) / 100.0,
    },
    Figure {
        key: "dispersion/perrysburg-english-learner-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Perrysburg: Share of pupils who are English learners, 2024-25",
        pinned: 0.023,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.english_learner) / 100.0,
    },
    Figure {
        key: "dispersion/toledo-progress-effect-size-below-zero",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How far Toledo value-added effect size sits below zero, 2024-25",
        pinned: 0.02,
        tolerance: 0.000_001,
        compute: |i| -i.toledo.card(|c| c.progress_effect_size),
    },
    Figure {
        key: "dispersion/toledo-progress-composite-below-zero",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How far Toledo value-added composite sits below zero, 2024-25",
        pinned: 5.07,
        tolerance: 0.000_001,
        compute: |i| -i.toledo.card(|c| c.progress_composite),
    },
    Figure {
        key: "dispersion/perrysburg-progress-effect-size-above-zero",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How far Perrysburg value-added effect size sits above zero, 2024-25",
        pinned: 0.17,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.progress_effect_size),
    },
    Figure {
        key: "dispersion/perrysburg-progress-composite-above-zero",
        owner: "crates/dispersion",
        unit: Unit::Ratio,
        label: "How far Perrysburg value-added composite sits above zero, 2024-25",
        pinned: 23.76,
        tolerance: 0.000_001,
        compute: |i| i.perrysburg.card(|c| c.progress_composite),
    },
    Figure {
        key: "dispersion/toledo-denominator-spread",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "How much higher Toledo spending reads per headcount pupil than per weighted one",
        pinned: 0.453_608_636_6,
        tolerance: 0.000_001,
        compute: |i| {
            let dollars = i.toledo.card(|c| c.operating_expenditure);
            let headcount = dollars / i.toledo.card(|c| c.unweighted_adm);
            let weighted = dollars / i.toledo.card(|c| c.weighted_adm);
            headcount / weighted - 1.0
        },
    },
    // --- Sub. H.B. 583 of the 134th, read from the enrolled act ---------------------------
    Figure {
        key: "project/hb583-sections-of-chapter-3317-reprinted",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Sections of R.C. 3317 that H.B. 583 reprints, and therefore amends",
        pinned: 13.0,
        tolerance: 0.0,
        compute: |_| reprinted_in(project::act::HB583, "3317."),
    },
    Figure {
        key: "project/hb583-uncodified-sections-reopened",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Uncodified sections of H.B. 110 that H.B. 583 reopens",
        pinned: 4.0,
        tolerance: 0.0,
        compute: |_| reprinted_in(project::act::HB583, "265."),
    },
    Figure {
        key: "project/hb583-sections-citing-the-assembly-section",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Sections of H.B. 583 that cite R.C. 3317.022, the section it does not reopen",
        pinned: 10.0,
        tolerance: 0.0,
        compute: |_| project::act::sections_citing(project::act::HB583, "3317.022").len() as f64,
    },
    // --- H.B. 643 of the 136th, the draft the model cannot price ---------------------------
    Figure {
        key: "project/hb-643-provisions",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Provisions in H.B. 643 of the 136th General Assembly, as introduced",
        pinned: 1.0,
        tolerance: 0.0,
        compute: |_| hb643().provisions.len() as f64,
    },
    Figure {
        key: "project/hb-643-provisions-priced",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of them this repository can price, which is none of them",
        pinned: 0.0,
        tolerance: 0.0,
        compute: |_| hb643().priced().len() as f64,
    },
    Figure {
        key: "project/cleveland-roll-forward-years",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Consecutive years in which Cleveland's renewal applications equal the prior \
                year's paid scholarships exactly",
        pinned: 12.0,
        tolerance: 0.0,
        compute: |_| {
            use project::scholarship::history::{self, Measure};
            let applied = history::series("cleveland", Measure::Applications);
            let paid = history::series("cleveland", Measure::Used);
            applied
                .iter()
                .filter(|(year, counts)| {
                    paid.get(&edfund_core::FiscalYear(year.0 - 1))
                        .and_then(|before| before.total)
                        .zip(counts.renewal)
                        .is_some_and(|(before, renewals)| (before - renewals).abs() < f64::EPSILON)
                })
                .count() as f64
        },
    },
    Figure {
        key: "project/cleveland-applications-per-payment-fy1997",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Cleveland scholarship applications per scholarship actually paid, FY1997",
        pinned: 3.12588,
        tolerance: 0.0005,
        compute: |_| {
            use project::scholarship::history::{self, Measure};
            let year = edfund_core::FiscalYear(1997);
            let total = |measure| {
                history::series("cleveland", measure)[&year]
                    .total
                    .expect("FY1997 publishes both totals")
            };
            total(Measure::Applications) / total(Measure::Used)
        },
    },
    Figure {
        key: "dispersion/edchoice-designated-buildings",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings designated for traditional EdChoice, 2026-2027",
        pinned: 513.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::designated::buildings()
                .iter()
                .filter(|b| b.designated)
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-designated-districts",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts holding at least one designated building, 2026-2027",
        pinned: 78.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::designated::by_district()
                .values()
                .filter(|(_, designated)| *designated > 0)
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-eligible-k8-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Share of the pupils a designated building makes eligible who are in grades \
                kindergarten through eight, 2024-2025, counting every building that spans the \
                boundary as a high school",
        pinned: 0.649_633_894_027,
        tolerance: 0.000_01,
        compute: |_| {
            dispersion::designated_editions::eligible_by_band(
                dispersion::designated_editions::Edition::Y2425,
            )
            .least_k8_share()
        },
    },
    Figure {
        key: "dispersion/edchoice-required-high-school-take-up",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Take-up among eligible pupils in grades nine to twelve that the published \
                average award would require, 2024-2025",
        pinned: 0.280_174_128_583,
        tolerance: 0.000_01,
        compute: |_| {
            let programmes = project::scholarship::report::programmes();
            let edchoice = &programmes["traditional-edchoice"];
            let ceiling = project::scholarship::greatest_k8_share(
                edchoice
                    .published_average
                    .expect("the report publishes this programme's average"),
            )
            .expect("the published average lies between the two grade ceilings");
            dispersion::designated_editions::eligible_by_band(
                dispersion::designated_editions::Edition::Y2425,
            )
            .required_take_up(edchoice.students, ceiling, true)
            .1
        },
    },
    Figure {
        key: "dispersion/edchoice-title1-misread-buildings",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings a reader misclassifies by taking the Title I column's name for its \
                rule rather than the three-year average the statute requires",
        pinned: 164.0,
        tolerance: 0.0,
        compute: |_| {
            use dispersion::designated::TITLE1_THRESHOLD;
            dispersion::designated::buildings()
                .iter()
                .filter(|b| {
                    b.title1_at_least_20
                        != b.title1_shares.iter().all(|s| *s >= TITLE1_THRESHOLD)
                })
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-ranking-2025-excluded-rows",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings the 2025 Performance Index ranking sheet holds that R.C. 3310.03 \
                excludes from the ranking",
        pinned: 359.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::rankings::rankings()
                .iter()
                .filter(|r| r.year == 2025 && !r.statutorily_ranked())
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-naive-2025-cut-misses",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Designated-list buildings a bottom-20% cut of the 2025 ranking sheet as \
                published fails to flag",
        pinned: 163.0,
        tolerance: 0.0,
        compute: |_| {
            let mut published: Vec<(f64, String)> = dispersion::rankings::rankings()
                .into_iter()
                .filter(|r| r.year == 2025)
                .filter_map(|r| r.performance_index.map(|pi| (pi, r.building_irn)))
                .collect();
            published.sort_by(|left, right| left.0.total_cmp(&right.0).then(left.1.cmp(&right.1)));
            let take = (published.len() as f64 * 0.20).ceil() as usize;
            let cut: std::collections::BTreeSet<String> =
                published.into_iter().take(take).map(|(_, irn)| irn).collect();
            dispersion::designated::buildings()
                .iter()
                .filter(|b| b.bottom_20_by_year[2] && !cut.contains(&b.building_irn))
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/title1-census-poverty-share",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "Share of Ohio's three-year Title I formula count that is Census Bureau poverty \
                rather than a collection Ohio makes",
        pinned: 0.9671,
        tolerance: 0.0001,
        compute: |_| {
            let counts = dispersion::title1::formula_counts();
            let sum = |field: fn(&dispersion::title1::FormulaCount) -> Option<f64>| {
                counts.iter().filter_map(field).sum::<f64>()
            };
            sum(|c| c.census_poverty) / sum(|c| c.total)
        },
    },
    Figure {
        key: "dispersion/edchoice-designations-on-ohio-collections",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Designations that rest on the four components Ohio collects, their districts \
                falling below twenty per cent on census poverty alone",
        pinned: 31.0,
        tolerance: 0.0,
        compute: |_| {
            use dispersion::designated::TITLE1_THRESHOLD;
            let mut poverty: std::collections::BTreeMap<String, Vec<f64>> =
                std::collections::BTreeMap::new();
            for count in dispersion::title1::formula_counts() {
                let share = match (count.census_poverty, count.population_5_to_17) {
                    (Some(children), Some(population)) if population > 0.0 => children / population,
                    _ => 0.0,
                };
                poverty.entry(count.district_irn).or_default().push(share);
            }
            let full = dispersion::title1::three_year_average();
            let moved: std::collections::BTreeSet<String> = poverty
                .into_iter()
                .filter(|(irn, shares)| {
                    let mean = shares.iter().sum::<f64>() / shares.len() as f64;
                    (mean >= TITLE1_THRESHOLD) != (full[irn] >= TITLE1_THRESHOLD)
                })
                .map(|(irn, _)| irn)
                .collect();
            dispersion::designated::buildings()
                .iter()
                .filter(|b| b.designated && moved.contains(&b.district_irn))
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-designations-on-the-read-column-alone",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Designations resting on the academic-distress column, the one input to the \
                determination this repository reads rather than derives",
        pinned: 2.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::designated::buildings()
                .iter()
                .filter(|b| b.option_a && !b.option_b)
                .count() as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-buildings-flagged-on-a-ceased-commission",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings the designated list flags as under an academic distress commission that \
                had ceased to exist before the school year the list governs",
        pinned: 5.0,
        tolerance: 0.0,
        compute: |_| {
            use dispersion::designated::EAST_CLEVELAND_IRN;
            dispersion::designated::buildings()
                .iter()
                .filter(|b| b.academic_distress && b.district_irn == EAST_CLEVELAND_IRN)
                .count() as f64
        },
    },
    // The three editions, and what moved between them. #471 recovered the two the department
    // deleted; these are the numbers #483 asks the corpus to state as a difference rather than a
    // level, because a node that binds only levels has bound nothing that can go stale when
    // eligibility moves.
    Figure {
        key: "dispersion/edchoice-designated-buildings-2425",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings designated for traditional EdChoice in the oldest surviving edition, \
                2024-2025",
        pinned: 460.0,
        tolerance: 0.0,
        compute: |_| {
            edchoice_edition_counts(dispersion::designated_editions::Edition::Y2425).0 as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-entrants-2526",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings that entered the designated set between the 2024-2025 and 2025-2026 \
                editions",
        pinned: 42.0,
        tolerance: 0.0,
        compute: |_| {
            use dispersion::designated_editions::Edition;
            edchoice_entrants(Edition::Y2425, Edition::Y2526, false) as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-entrants-2627",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings that entered the designated set between the 2025-2026 and 2026-2027 \
                editions",
        pinned: 38.0,
        tolerance: 0.0,
        compute: |_| {
            use dispersion::designated_editions::Edition;
            edchoice_entrants(Edition::Y2526, Edition::Y2627, false) as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-entrants-through-the-academic-distress-route",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings that entered the designated set through the academic-distress route \
                across both transitions \u{2014} the route that moves nobody",
        pinned: 0.0,
        tolerance: 0.0,
        compute: |_| {
            EDCHOICE_TRANSITIONS
                .into_iter()
                .map(|(before, after)| edchoice_entrants(before, after, true))
                .sum::<usize>() as f64
        },
    },
    Figure {
        key: "dispersion/edchoice-departures-on-the-academic-distress-route",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Buildings that left the designated set across both transitions holding the \
                academic-distress route",
        pinned: 1.0,
        tolerance: 0.0,
        compute: |_| {
            EDCHOICE_TRANSITIONS
                .into_iter()
                .map(|(before, after)| edchoice_departures_on_option_a(before, after))
                .sum::<usize>() as f64
        },
    },
    // The capacity measure's denominator. `project::capacity_denominator`, which runs
    // R.C. 3317.017(B) over the three counts the plan itself uses.
    Figure {
        key: "project/capacity-local-charge-statewide",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The local capacity charge across the 609 districts, with the pupil count \
                multiplied back out \u{2014} the blend times the rate, and nothing else",
        pinned: 8_894_277_590.485_88,
        tolerance: 1.0,
        compute: |_| project::capacity_denominator::statewide_local_charge(),
    },
    Figure {
        key: "project/capacity-aid-on-base-cost-enrolled-adm",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "State aid the capacity measure reaches on the statute's own denominator: the \
                state share of base cost plus the four categoricals that ride on its percentage",
        pinned: 4_512_585_439.121_697,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::statewide(
                project::capacity_denominator::Basis::BaseCostEnrolled,
            )
        },
    },
    Figure {
        key: "project/capacity-aid-on-the-resident-count",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same aid with local capacity divided by Table SD-1's resident count instead",
        pinned: 5_355_046_940.892_493,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::statewide(project::capacity_denominator::Basis::Resident)
        },
    },
    Figure {
        key: "project/capacity-denominator-exposure",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What re-basing local capacity to the resident count would cost the state, net",
        pinned: 842_461_501.770_804_8,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::exposure(project::capacity_denominator::Basis::Resident)
                .net()
        },
    },
    Figure {
        key: "project/targeted-assistance-wealth-tier-as-written",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Targeted assistance's wealth tier on the residence-flavored count the statute \
                itself uses",
        pinned: 1_030_296_442.066_495_8,
        tolerance: 200.0,
        compute: |_| project::capacity_denominator::targeted_assistance_on_the_resident_count().0,
    },
    Figure {
        key: "project/targeted-assistance-wealth-tier-on-the-resident-count",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And on Table SD-1's full resident count, with the enrolled-ADM multiplier held \
                fixed \u{2014} the eight channels the statute's own adjustment does not reach",
        pinned: 1_463_407_246.077_830_3,
        tolerance: 200.0,
        compute: |_| project::capacity_denominator::targeted_assistance_on_the_resident_count().1,
    },
    Figure {
        key: "project/capacity-denominator-charge-relief",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The half of re-basing that is relief on the local charge itself \u{2014} what a \
                district would be credited for children the state funds through another unit",
        pinned: 659_062_635.507_350_2,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::decompose(project::capacity_denominator::Basis::Resident)
                .charge_relief
        },
    },
    Figure {
        key: "project/capacity-denominator-categorical-half",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the half that moves through the categoricals \u{2014} a denominator \
                correction confined to the channel the statute's arithmetic does not cancel",
        pinned: 183_398_866.263_454_8,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::categorical_exposure(
                project::capacity_denominator::Basis::Resident,
            )
            .net()
        },
    },
    Figure {
        key: "project/categorical-correction-gain",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a categorical-confined correction would add for the districts that gain by it",
        pinned: 191_246_083.614_322_96,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::categorical_exposure(
                project::capacity_denominator::Basis::Resident,
            )
            .gain
        },
    },
    Figure {
        key: "project/categorical-correction-loss",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it would take off the 119 that lose by it, against $57.5m on the \
                wholesale re-basing \u{2014} they lose through the charge, not the percentage",
        pinned: 7_847_217.350_868_164,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::categorical_exposure(
                project::capacity_denominator::Basis::Resident,
            )
            .loss
        },
    },
    Figure {
        key: "project/categorical-correction-to-the-repealed-supplements-districts",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the correction would give the 36 districts supplemental targeted assistance \
                covered, against the $52.5m H.B. 96 repealed",
        pinned: 48_688_914.297_595_255,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::against_the_repealed_supplement(
                project::capacity_denominator::Basis::Resident,
            )
            .0
        },
    },
    Figure {
        key: "project/categorical-correction-beyond-the-repealed-supplement",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it would give the districts that supplement never reached, because its \
                second gate was a wealth test",
        pinned: 142_557_169.316_727_85,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::against_the_repealed_supplement(
                project::capacity_denominator::Basis::Resident,
            )
            .1
        },
    },
    Figure {
        key: "project/capacity-denominator-exposure-loss",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what it would take off the districts that lose by it \u{2014} the second sign, \
                which a correction priced on the gainers alone does not see",
        pinned: 57_464_582.255_979_516,
        tolerance: 1.0,
        compute: |_| {
            project::capacity_denominator::exposure(project::capacity_denominator::Basis::Resident)
                .loss
        },
    },
    Figure {
        key: "project/capacity-denominator-losers",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose aid would fall if local capacity were divided by the resident \
                count \u{2014} the net open-enrollment-in districts",
        pinned: 119.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| {
            project::capacity_denominator::exposure(project::capacity_denominator::Basis::Resident)
                .losers as f64
        },
    },
    Figure {
        key: "project/capacity-denominator-districts-leaving-the-floor",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts on the 10% minimum state share under the statute's denominator and off \
                it under the resident count, of 138",
        pinned: 33.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| {
            project::capacity_denominator::exposure(project::capacity_denominator::Basis::Resident)
                .leave_the_floor as f64
        },
    },
    Figure {
        key: "project/the-plans-own-resident-adjustment",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Pupils R.C. 3317.0217(C)(1)'s open-enrollment adjustment moves statewide",
        pinned: 2_098.196_313_999_995_7,
        tolerance: 0.01,
        compute: |_| project::capacity_denominator::resident_gap().0,
    },
    Figure {
        key: "project/resident-less-enrolled-gap",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Pupils Table SD-1 counts as resident in a district that its base cost enrolled \
                ADM does not \u{2014} every channel of R.C. 3317.03(A)(2) together",
        pinned: 222_922.710_800_000_12,
        tolerance: 1.0,
        compute: |_| project::capacity_denominator::resident_gap().1,
    },
    Figure {
        key: "project/weighted-categorical-entitlement",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Special education, English learner and career-technical entitlement for the 609 \
                districts at a state share of one",
        pinned: 2_432_327_661.000_712,
        tolerance: 1.0,
        compute: |_| project::capacity_denominator::weighted_categorical_entitlement().0,
    },
    Figure {
        key: "project/weighted-categorical-local-share",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share of that entitlement the local capacity measure takes off, which the \
                community and STEM school unit is charged none of",
        pinned: 0.665_967_472_431_025_5,
        tolerance: 1e-9,
        compute: |_| {
            let (entitlement, paid) =
                project::capacity_denominator::weighted_categorical_entitlement();
            (entitlement - paid) / entitlement
        },
    },
    Figure {
        key: "project/capacity-divergence-correlation",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Correlation between a district's resident-to-funded pupil ratio and its published \
                state share percentage, over 609 \u{2014} the divergence orders nothing",
        pinned: 0.065_683_238_353_744_5,
        tolerance: 1e-9,
        compute: |_| project::capacity_denominator::divergence_correlation(),
    },
    // Issue #410: which bounds in the modelled formula cannot bind, or never have. One cannot
    // and none never has; the figures below are the census's shape and the counts in it the
    // corpus had not held before. The clawback clamp's 22 is already
    // `project/open-enrolment-clawback-districts` and is not exported twice. Computed by `project::bounds`, pinned in
    // `crates/project/tests/the_bounds_that_cannot_bind_and_the_ones_that_never_have.rs`.
    Figure {
        key: "project/bounds-in-the-modelled-formula",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Floors, ceilings, clamps at zero, greater-ofs and lesser-ofs the modeled formula \
                contains, across base cost, local capacity, the categoricals, the guarantee and \
                transportation",
        pinned: 38.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::bounds::Bound::all().len() as f64,
    },
    Figure {
        key: "project/bounds-that-cannot-bind",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of those, the bounds no input can put in force as the section stands \u{2014} \
                R.C. 3317.011(F)(6)(c), whose input (F)(3)(c) has already floored past it",
        pinned: 1.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |_| project::bounds::cannot_bind().len() as f64,
    },
    Figure {
        key: "project/bounds-that-have-never-bound",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Bounds the modeled formula states that could be reached and that no Ohio \
                district in the department's FY2027 model reaches \u{2014} the null result issue \
                #410 asked to be reported as one",
        pinned: 0.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| project::bounds::never_bound(&i.panel).len() as f64,
    },
    // The census's two ends, which are the two numbers a reader takes off the ranked chart on
    // `/bounds`. Positional and not named after a bound on purpose: if some other bound became
    // the most-reached, these would follow it and the series' endpoint rule would still hold,
    // while `thirty_eight_bounds_and_where_each_one_is_the_operative_term` — which pins the
    // whole table, bound by bound — is what would say the labels below had gone stale.
    Figure {
        key: "project/bounds-the-most-reached-is-operative-for",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts on the most-reached bound in the modeled formula, which is R.C. \
                3317.011(F)(5)(b)'s floor of one EMIS support employee",
        pinned: 554.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| census_extreme(i, Extreme::Most) as f64,
    },
    Figure {
        key: "project/bounds-the-least-reached-is-operative-for",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts on the least-reached bound in the modeled formula, which is R.C. \
                3317.011(F)(6)(c)'s floor of one leadership support staff \u{2014} the one no \
                input can put in force",
        pinned: 0.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| census_extreme(i, Extreme::Least) as f64,
    },
    Figure {
        key: "project/bounds-in-base-cost",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the modeled formula's bounds, the ones R.C. 3317.011 and 3317.02 state over \
                base cost \u{2014} the staffing floors and ceilings, the size bands and the \
                single-year enrolled ADM",
        pinned: 13.0,
        tolerance: 0.0,
        compute: |_| family_size(project::bounds::Family::BaseCost),
    },
    Figure {
        key: "project/bounds-in-local-capacity",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the modeled formula's bounds, the ones R.C. 3317.017 states over local \
                capacity and the state share it produces",
        pinned: 4.0,
        tolerance: 0.0,
        compute: |_| family_size(project::bounds::Family::LocalCapacity),
    },
    Figure {
        key: "project/bounds-in-the-categoricals",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the modeled formula's bounds, the ones R.C. 3317.022, 3317.051 and 3317.0217 \
                state over the categorical payments \u{2014} disadvantaged pupil impact aid, \
                gifted units and targeted assistance",
        pinned: 9.0,
        tolerance: 0.0,
        compute: |_| family_size(project::bounds::Family::Categoricals),
    },
    Figure {
        key: "project/bounds-in-the-guarantee",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the modeled formula's bounds, the ones R.C. 3317.019 and the uncodified \
                transition supplement state over the guarantee and the clawback beside it",
        pinned: 5.0,
        tolerance: 0.0,
        compute: |_| family_size(project::bounds::Family::Guarantee),
    },
    Figure {
        key: "project/bounds-in-transportation",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the modeled formula's bounds, the ones R.C. 3317.0212 and the special \
                education transportation line state over the transportation payment",
        pinned: 7.0,
        tolerance: 0.0,
        compute: |_| family_size(project::bounds::Family::Transportation),
    },
    Figure {
        key: "project/districts-on-the-capacity-rate-ceiling",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose local capacity percentage is capped at 0.025 \u{2014} the \
                fortieth rank R.C. 3317.017(A)(4)(d)(i) states the ceiling against, so the count \
                is fixed by construction",
        pinned: 40.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| project::bounds::Bound::CapacityRateCeiling.binds(r))
                .count() as f64
        },
    },
    Figure {
        key: "project/districts-the-decrease-threshold-floor-governs",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts for which R.C. 3317.019(C)(1)'s floor of twenty pupils, rather than \
                ten per cent of last year's count, sets the open-enrollment decrease threshold",
        pinned: 499.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| project::bounds::Bound::DecreaseThresholdFloor.binds(r))
                .count() as f64
        },
    },
    Figure {
        key: "project/districts-the-decrease-threshold-floor-spares",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts that lost more than ten per cent of their open-enrollment count and not \
                more than twenty pupils \u{2014} charged under the percentage alone, charged \
                nothing under the floor",
        pinned: 71.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| project::bounds::spared_by_the_decrease_threshold_floor(&i.panel) as f64,
    },
    Figure {
        key: "project/districts-the-capacity-tier-pays-nothing-for-wealth",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose capacity index is under 1 \u{2014} at or above the median \
                district's weighted wealth \u{2014} and so paid nothing by targeted assistance's \
                capacity tier under R.C. 3317.0217(B)(4)(a)(i)",
        pinned: 304.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| project::bounds::Bound::CapacityTierZero.binds(r))
                .count() as f64
        },
    },
    Figure {
        key: "project/districts-the-wealth-tier-pays-nothing",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose wealth index is under 0.8 and so paid nothing by targeted \
                assistance's wealth tier under R.C. 3317.0217(C)(4)(a)",
        pinned: 171.0,
        tolerance: 0.0,
        #[allow(clippy::cast_precision_loss)]
        compute: |i| {
            i.panel
                .iter()
                .filter(|r| project::bounds::Bound::WealthTierZero.binds(r))
                .count() as f64
        },
    },
    // #396: the partition that did not need fitting. `project::lost_pupils` extends the identity
    // to every district and runs a k-means once to show what it recovers. What the corpus
    // quotes from it is a wealth gradient among the districts that lost pupils, the cluster's
    // siblings outside the guarantee, and the ceilings the fit reached — the last so that a
    // negative result rests on a number a gate re-computes rather than on a sentence.
    Figure {
        key: "project/districts-the-identity-reaches",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the floor-over-formula identity places, of the 609 in the panel -- the \
                denominator every count on the two-term plane is taken over",
        pinned: 607.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.standings.len() as f64,
    },
    Figure {
        key: "project/districts-the-enrollment-term-carries",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts held above the formula for which the enrollment term carries the \
                majority of the log multiple",
        pinned: 96.0,
        tolerance: 0.0,
        compute: |i| carried_by(i, project::guarantee_origin::Origin::EnrollmentLoss),
    },
    Figure {
        key: "project/districts-the-per-pupil-term-carries",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts held above the formula for which the per-pupil term carries the \
                majority",
        pinned: 197.0,
        tolerance: 0.0,
        compute: |i| carried_by(i, project::guarantee_origin::Origin::CapacityGrowth),
    },
    Figure {
        key: "project/formula-districts-that-lost-pupils",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 314 formula districts the identity reaches, how many have fewer pupils \
                than in FY2020",
        pinned: 252.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.formula_that_lost_pupils as f64,
    },
    Figure {
        key: "project/formula-districts-paid-more-per-pupil-than-fy2020",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 314, how many the FY2027 formula pays more per pupil than the FY2020 \
                regime did -- the four exceptions all grew",
        pinned: 310.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.formula_paid_more_per_pupil as f64,
    },
    Figure {
        key: "project/formula-districts-paid-less-per-pupil-than-fy2020",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 314, how many the FY2027 formula pays less per pupil than the FY2020 \
                regime did -- the wedge that would hold a district put on the floor by the \
                formula paying less per child, and every one of these four grew",
        pinned: 4.0,
        tolerance: 0.0,
        compute: |i| (i.lost_pupils.formula - i.lost_pupils.formula_paid_more_per_pupil) as f64,
    },
    Figure {
        key: "project/districts-that-lost-pupils-since-fy2020",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts with fewer pupils than in FY2020, held or not, of the 607 the identity \
                reaches",
        pinned: 514.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_by_capacity.iter().map(|f| f.districts).sum::<usize>() as f64,
    },
    Figure {
        key: "project/lost-pupils-least-wealthy-fifth-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The least-wealthy fifth of the districts that lost pupils, by published capacity per pupil",
        pinned: 102.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(1).districts as f64,
    },
    Figure {
        key: "project/lost-pupils-least-wealthy-fifth-held",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 102 least-wealthy districts that lost pupils, how many the FY2027 \
                guarantee holds",
        pinned: 15.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(1).held as f64,
    },
    Figure {
        key: "project/lost-pupils-second-fifth-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The second fifth of the districts that lost pupils, by published capacity per \
                pupil",
        pinned: 102.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(2).districts as f64,
    },
    Figure {
        key: "project/lost-pupils-second-fifth-held",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The second fifth by capacity per pupil, of 102",
        pinned: 26.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(2).held as f64,
    },
    Figure {
        key: "project/lost-pupils-third-fifth-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The third fifth of the districts that lost pupils -- the one the per-pupil term \
                crosses zero in",
        pinned: 102.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(3).districts as f64,
    },
    Figure {
        key: "project/lost-pupils-third-fifth-held",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The third fifth, of 102 -- where the per-pupil term crosses zero",
        pinned: 56.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(3).held as f64,
    },
    Figure {
        key: "project/lost-pupils-fourth-fifth-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The fourth fifth of the districts that lost pupils, by published capacity per \
                pupil",
        pinned: 102.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(4).districts as f64,
    },
    Figure {
        key: "project/lost-pupils-fourth-fifth-held",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The fourth fifth, of 102",
        pinned: 84.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(4).held as f64,
    },
    Figure {
        key: "project/lost-pupils-wealthiest-fifth-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The wealthiest fifth of the districts that lost pupils, which carries the \
                remainder of the 514",
        pinned: 106.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(5).districts as f64,
    },
    Figure {
        key: "project/lost-pupils-wealthiest-fifth-held",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 106 wealthiest districts that lost pupils, how many the guarantee holds",
        pinned: 81.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.lost_fifth(5).held as f64,
    },
    Figure {
        key: "project/enrollment-cluster-in-the-third-fifth-of-those-that-lost-pupils",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the enrollment cluster's 89 sit in the third wealth fifth of the \
                districts that lost pupils",
        pinned: 40.0,
        tolerance: 0.0,
        compute: |i| {
            i.lost_pupils.lost_fifth(3).by_population
                [project::lost_pupils::Population::EnrollmentLoss.index()] as f64
        },
    },
    Figure {
        key: "project/capacity-cluster-in-the-fourth-fifth-of-those-that-lost-pupils",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the capacity cluster's 98 sit in the fourth wealth fifth of the \
                districts that lost pupils",
        pinned: 67.0,
        tolerance: 0.0,
        compute: |i| {
            i.lost_pupils.lost_fifth(4).by_population
                [project::lost_pupils::Population::CapacityGrowth.index()] as f64
        },
    },
    Figure {
        key: "project/minimum-share-in-the-wealthiest-fifth-of-those-that-lost-pupils",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the 106 minimum-share districts the identity reaches sit in the \
                wealthiest fifth of the districts that lost pupils",
        pinned: 75.0,
        tolerance: 0.0,
        compute: |i| {
            i.lost_pupils.lost_fifth(5).by_population
                [project::lost_pupils::Population::MinimumShare.index()] as f64
        },
    },
    Figure {
        key: "project/per-pupil-term-least-wealthy-fifth-of-those-that-lost-pupils-negative",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The median per-pupil term in the least-wealthy fifth of the districts that lost \
                pupils: the FY2027 formula pays a quarter more per pupil than the FY2020 regime. \
                Negative; pinned as a magnitude",
        pinned: 0.274,
        tolerance: 0.0005,
        compute: |i| i.lost_pupils.lost_fifth(1).median_per_pupil_term.abs(),
    },
    Figure {
        key: "project/per-pupil-term-third-fifth-of-those-that-lost-pupils-negative",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same in the third fifth, where it is nearly zero. Negative; pinned as a \
                magnitude",
        pinned: 0.074,
        tolerance: 0.0005,
        compute: |i| i.lost_pupils.lost_fifth(3).median_per_pupil_term.abs(),
    },
    Figure {
        key: "project/per-pupil-term-fourth-fifth-of-those-that-lost-pupils",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same in the fourth fifth, where it has crossed: capacity outran a frozen \
                cost side",
        pinned: 0.344,
        tolerance: 0.0005,
        compute: |i| i.lost_pupils.lost_fifth(4).median_per_pupil_term,
    },
    Figure {
        key: "project/per-pupil-term-wealthiest-fifth-of-those-that-lost-pupils",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The same in the wealthiest fifth",
        pinned: 0.572,
        tolerance: 0.0005,
        compute: |i| i.lost_pupils.lost_fifth(5).median_per_pupil_term,
    },
    Figure {
        key: "project/grew-wealthiest-fifth-held",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 21 wealthiest districts that did NOT lose pupils, how many the guarantee \
                holds -- against none of the 18 least wealthy",
        pinned: 14.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.grew_by_capacity[4].held as f64,
    },
    Figure {
        key: "project/enrollment-clusters-siblings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Formula districts that lost pupils at the enrollment cluster's median rate or \
                faster -- 11.9% since FY2020 -- and are not on the guarantee",
        pinned: 64.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.siblings.profile.districts as f64,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-adm",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Their current-year enrolled ADM",
        pinned: 81_391.98,
        tolerance: 0.005,
        compute: |i| i.lost_pupils.siblings.profile.adm,
    },
    Figure {
        key: "project/enrollment-cluster-median-disadvantaged",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The enrollment cluster's median economically disadvantaged share, on the \
                profile report's measure",
        pinned: 0.5215,
        tolerance: 0.00005,
        compute: |i| i.lost_pupils.cluster.median_disadvantaged,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-median-disadvantaged",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The siblings' median economically disadvantaged share, on the same measure -- \
                poorer than the cluster",
        pinned: 0.5817,
        tolerance: 0.00005,
        compute: |i| i.lost_pupils.siblings.profile.median_disadvantaged,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-median-capacity-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The siblings' median published local capacity per pupil, against the cluster's \
                $5,184",
        pinned: 4235.15,
        tolerance: 0.005,
        compute: |i| i.lost_pupils.siblings.profile.median_capacity,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-median-state-share",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The siblings' median state share of base cost, against the cluster's 39.6%",
        pinned: 0.497,
        tolerance: 0.0005,
        compute: |i| i.lost_pupils.siblings.profile.median_state_share,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-median-per-pupil-term-negative",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "The siblings' median per-pupil term, against the cluster's -0.043: the plan's \
                per-pupil raise is what carried them over the floor. Negative; pinned as a \
                magnitude",
        pinned: 0.316,
        tolerance: 0.0005,
        compute: |i| i.lost_pupils.siblings.profile.median_per_pupil_term.abs(),
    },
    Figure {
        key: "project/enrollment-clusters-siblings-formula-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the FY2027 formula pays the median sibling per current pupil",
        pinned: 8542.0,
        tolerance: 0.5,
        compute: |i| i.lost_pupils.siblings.median_formula_per_pupil,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-base-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The median sibling's FY2020 base per FY2020 pupil",
        pinned: 5776.0,
        tolerance: 0.5,
        compute: |i| i.lost_pupils.siblings.median_base_per_pupil,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-headroom",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The siblings' formula aid over their floors, summed",
        pinned: 100_805_627.62,
        tolerance: 0.005,
        compute: |i| i.lost_pupils.siblings.headroom,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-median-headroom",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The median sibling's formula aid over its floor",
        pinned: 1_201_355.45,
        tolerance: 0.005,
        compute: |i| i.lost_pupils.siblings.median_headroom,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-median-margin-over-floor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far above its floor the median sibling's formula aid sits, as a fraction of \
                the floor",
        pinned: 0.1794,
        tolerance: 0.00005,
        compute: |i| i.lost_pupils.siblings.median_formula_over_floor - 1.0,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-median-years-to-floor",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "Years until the median sibling reaches its floor at its own FY2024-FY2026 rate, \
                undamped, over the 62 still falling",
        pinned: 4.14,
        tolerance: 0.005,
        compute: |i| i.lost_pupils.siblings.median_years_to_floor,
    },
    Figure {
        key: "project/enrollment-clusters-siblings-held-by-fy2032",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the 64 the enacted anchor holds by FY2032 at the shipped damping",
        pinned: 5.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.siblings_held_fy2032 as f64,
    },
    Figure {
        key: "project/staffing-floors-newly-guaranteed-siblings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the enrollment cluster's 64 siblings, how many R.C. 3317.011's staffing floors \
                alone hold off the guarantee",
        pinned: 16.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.size_terms[0].siblings.newly_guaranteed as f64,
    },
    Figure {
        key: "project/capacity-tier-newly-guaranteed-siblings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the same 64, how many targeted assistance's capacity tier alone holds off it",
        pinned: 23.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.size_terms[1].siblings.newly_guaranteed as f64,
    },
    Figure {
        key: "project/size-terms-newly-guaranteed-siblings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the same 64, how many the two size-dependent terms hold off it together -- \
                against the 136 the pair moves statewide",
        pinned: 35.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.size_terms[2].siblings.newly_guaranteed as f64,
    },
    Figure {
        key: "project/size-terms-newly-guaranteed-statewide",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts the two size-dependent terms hold off the guarantee statewide, of which \
                the siblings are 35",
        pinned: 136.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.size_terms[2].statewide as f64,
    },
    Figure {
        key: "project/size-terms-worth-to-the-siblings-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the two terms pay the 64 siblings per base cost enrolled pupil",
        pinned: 1054.0,
        tolerance: 0.5,
        compute: |i| i.lost_pupils.size_terms[2].siblings.per_pupil(),
    },
    Figure {
        key: "project/size-terms-worth-to-the-cluster-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What they pay the enrollment cluster's 89 on the same denominator -- the \
                comparison, since the cluster is already on the floor",
        pinned: 384.0,
        tolerance: 0.5,
        compute: |i| i.lost_pupils.size_terms[2].cluster.per_pupil(),
    },
    Figure {
        key: "project/size-terms-siblings-expected-from-size",
        owner: "crates/project",
        unit: Unit::Ratio,
        label: "How many of the 64 the two terms would move if each ADM band's siblings moved at \
                that band's non-sibling rate -- against the 35 observed",
        pinned: 34.6,
        tolerance: 0.005,
        compute: |i| i.lost_pupils.expected_from_size,
    },
    Figure {
        key: "project/siblings-the-size-terms-leave",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Siblings the two size-dependent terms leave off the guarantee -- the larger ones",
        pinned: 29.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.unmoved.len() as f64,
    },
    Figure {
        key: "project/siblings-the-size-terms-leave-median-adm",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "Their median current-year enrolled ADM, against 635.6 for the 35 the terms move",
        pinned: 1846.0071,
        tolerance: 0.01,
        compute: |i| i.lost_pupils.unmoved_median_adm,
    },
    Figure {
        key: "project/siblings-the-size-terms-move-median-adm",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "The median current-year enrolled ADM of the 35 the two terms do move",
        pinned: 635.5645,
        tolerance: 0.01,
        compute: |i| i.lost_pupils.moved_median_adm,
    },
    Figure {
        key: "project/siblings-the-size-terms-leave-headroom",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the 29 stand above their FY2020 base, summed",
        pinned: 68_572_895.0,
        tolerance: 0.5,
        compute: |i| i.lost_pupils.unmoved.iter().map(|row| row.gap).sum(),
    },
    Figure {
        key: "project/siblings-the-size-terms-leave-base-cost-share-covers",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 29, how many have a base cost state share larger than their whole distance \
                from the floor",
        pinned: 28.0,
        tolerance: 0.0,
        compute: |i| project::size_incidence::covering(&i.lost_pupils.unmoved)[0] as f64,
    },
    Figure {
        key: "project/siblings-the-size-terms-leave-dpia-covers",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 29, how many have a DPIA payment larger than that distance -- the same \
                test, on the categorical the cluster's poverty would suggest",
        pinned: 4.0,
        tolerance: 0.0,
        compute: |i| project::size_incidence::covering(&i.lost_pupils.unmoved)[3] as f64,
    },
    Figure {
        key: "project/cluster-and-siblings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The enrollment cluster and its siblings unioned -- 89 and 64",
        pinned: 153.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.cluster_and_siblings as f64,
    },
    Figure {
        key: "project/shrinking-at-the-clusters-median-rate",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts shrinking at the cluster's median rate or faster, whatever the \
                guarantee does for them -- a different population from the 153",
        pinned: 169.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.shrinking_at_the_cluster_rate as f64,
    },
    Figure {
        key: "project/decline-response-mirror-beside-to-the-siblings",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the mirrored `[M]` written beside `[L]`, `[M]` and `[O]` pays the 64 \
                siblings -- the districts that lost pupils and the floor does not hold",
        pinned: 19_692_848.91,
        tolerance: 0.005,
        compute: |i| i.reach.on(&i.reach.mirror_beside, &i.reach.siblings).delta,
    },
    Figure {
        key: "project/decline-response-mirror-beside-to-the-siblings-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same, per pupil of the siblings' own ADM, against $233.76 to the cluster",
        pinned: 241.95,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .on(&i.reach.mirror_beside, &i.reach.siblings)
                .per_pupil()
        },
    },
    Figure {
        key: "project/decline-response-mirror-beside-to-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the same mirror pays the 89 the floor caught -- the population every \
                earlier pricing of a decline response was against",
        pinned: 46_020_643.67,
        tolerance: 0.005,
        compute: |i| i.reach.on(&i.reach.mirror_beside, &i.reach.cluster).delta,
    },
    Figure {
        key: "project/decline-response-mirror-inside-h-to-the-siblings",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the same mirror pays the 64 when it is written inside `[H]` instead, where \
                `[L1]`'s subtrahend can reach it",
        pinned: 19_112_356.87,
        tolerance: 0.005,
        compute: |i| i.reach.on(&i.reach.mirror_inside, &i.reach.siblings).delta,
    },
    Figure {
        key: "project/decline-response-mirror-inside-h-to-the-cluster",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What it pays the 89 written inside `[H]` -- the same choice of line, an order of \
                magnitude for them and almost nothing for the siblings",
        pinned: 4_195_897.42,
        tolerance: 0.005,
        compute: |i| i.reach.on(&i.reach.mirror_inside, &i.reach.cluster).delta,
    },
    Figure {
        key: "project/decline-response-rolling-count-to-the-siblings",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What recomputing the formula on a rolling pupil count pays the 64 siblings",
        pinned: 22_359_204.12,
        tolerance: 0.005,
        compute: |i| i.reach.on(&i.reach.rolling_count, &i.reach.siblings).delta,
    },
    Figure {
        key: "project/decline-response-rolling-count-to-the-siblings-per-pupil",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same per pupil, against $19.82 to the cluster -- the shape's ratio between \
                the two populations is the widest of the four",
        pinned: 274.71,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .on(&i.reach.rolling_count, &i.reach.siblings)
                .per_pupil()
        },
    },
    Figure {
        key: "project/decline-response-ratchet-to-the-siblings",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What a prior-year ratchet walked to FY2032 at the shipped damping pays the 64 \
                siblings, against nothing at all to the 89",
        pinned: 14_794_631.13,
        tolerance: 0.005,
        compute: |i| i.reach.on(&i.reach.ratchet_fy2032, &i.reach.siblings).delta,
    },
    Figure {
        key: "project/decline-response-ratchet-moves-siblings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the 64 a prior-year ratchet moves by more than half a cent",
        pinned: 59.0,
        tolerance: 0.0,
        compute: |i| i.reach.on(&i.reach.ratchet_fy2032, &i.reach.siblings).moved as f64,
    },
    Figure {
        key: "project/decline-response-ratchet-moves-cluster-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the 89 it moves -- a second floor under a floor that already holds \
                every one of them is slack",
        pinned: 0.0,
        tolerance: 0.0,
        compute: |i| i.reach.on(&i.reach.ratchet_fy2032, &i.reach.cluster).moved as f64,
    },
    Figure {
        key: "project/decline-response-dated-phase-down-moves-siblings",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the 64 a dated phase-down of the FY2027 guarantee list moves -- they \
                are not on the list, and the date is why",
        pinned: 0.0,
        tolerance: 0.0,
        compute: |i| {
            i.reach
                .on(&i.reach.dated_phase_down, &i.reach.siblings)
                .moved as f64
        },
    },
    Figure {
        key: "project/decline-response-dated-phase-down-moves-cluster-districts",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the 89 it moves, which is the whole of its reach",
        pinned: 7.0,
        tolerance: 0.0,
        compute: |i| {
            i.reach
                .on(&i.reach.dated_phase_down, &i.reach.cluster)
                .moved as f64
        },
    },
    Figure {
        key: "project/the-siblings-share-of-the-least-wealthy-fifths-rolling-count",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The 64 siblings' share of the dollars the rolling count sends the least-wealthy \
                fifth outside the cluster -- 22 of that fifth's 103 districts",
        pinned: 0.385_485,
        tolerance: 0.000_005,
        compute: |i| {
            i.reach
                .split(
                    &i.reach.rolling_count,
                    project::anchor_incidence::Axis::Valuation,
                    1,
                )
                .inside_share()
        },
    },
    Figure {
        key: "project/the-rolling-counts-least-wealthy-fifth-per-pupil-without-the-siblings",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the rolling count pays the least-wealthy fifth per pupil with the siblings \
                taken out of it, against $166.55 with them and $8.76 to the wealthiest fifth",
        pinned: 119.285_3,
        tolerance: 0.005,
        compute: |i| {
            i.reach
                .split(
                    &i.reach.rolling_count,
                    project::anchor_incidence::Axis::Valuation,
                    1,
                )
                .outside_per_pupil()
        },
    },
    Figure {
        key: "project/the-mirror-inside-h-absorbed-on-the-siblings",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share of the mirror written inside `[H]` that the floors take back from the \
                64 siblings, who are not on one",
        pinned: 0.029_477,
        tolerance: 0.000_005,
        compute: |i| i.reach.absorbed_inside.0.absorbed_share(),
    },
    Figure {
        key: "project/the-mirror-inside-h-absorbed-on-the-cluster",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share it takes back from the 89, who are -- the same shape, the same line, \
                and thirty times the absorption",
        pinned: 0.908_826,
        tolerance: 0.000_005,
        compute: |i| i.reach.absorbed_inside.1.absorbed_share(),
    },
    Figure {
        key: "project/the-mirror-inside-h-absorbed-on-the-siblings-nearest-the-floor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The share it takes back from the half of the 64 nearest their own floors, \
                against nothing at all from the further half",
        pinned: 0.075_963,
        tolerance: 0.000_005,
        compute: |i| i.reach.absorbed_by_headroom.0.absorbed_share(),
    },
    Figure {
        key: "project/the-siblings-on-the-floor-by-fy2036-undamped",
        owner: "crates/project",
        unit: Unit::Count,
        label: "How many of the 64 the enacted anchor has caught by FY2036 with the damping off, \
                against 5 at the damping that ships",
        pinned: 38.0,
        tolerance: 0.0,
        compute: |i| i.reach.siblings_on_the_floor_fy2036.1 as f64,
    },
    Figure {
        key: "project/decline-response-mirror-beside-over-the-153",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the mirror beside the floors pays the cluster and the siblings unioned",
        pinned: 65_713_492.58,
        tolerance: 0.005,
        compute: |i| i.reach.on(&i.reach.mirror_beside, &i.reach.union).delta,
    },
    Figure {
        key: "project/decline-response-mirror-beside-over-the-169",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What it pays every district shrinking at the cluster's median rate or faster, \
                which is a different population and a larger sum",
        pinned: 69_915_878.09,
        tolerance: 0.005,
        compute: |i| i.reach.on(&i.reach.mirror_beside, &i.reach.shrinking).delta,
    },
    Figure {
        key: "project/fitted-partition-best-cluster-ceiling",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The most districts any k-means on six profile variables, at k from 2 to 9 or \
                seeded from the typology, can label right on the enrollment cluster against the \
                rest -- one more than the 518 a single cell scores",
        pinned: 519.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.best_cluster_ceiling() as f64,
    },
    Figure {
        key: "project/one-cell-cluster-ceiling",
        owner: "crates/project",
        unit: Unit::Count,
        label: "What one cell scores on the cluster: everyone outside it, 607 less 89",
        pinned: 518.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.trivial_cluster_ceiling() as f64,
    },
    Figure {
        key: "project/fitted-partition-membership-ceiling-at-nine",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The most a nine-cell k-means on six profile variables can label right on \
                guarantee membership, of 607",
        pinned: 432.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.at(9).ceilings.membership as f64,
    },
    Figure {
        key: "project/typology-membership-ceiling",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The same for the department's 2013 typology, nine categories, of 607",
        pinned: 384.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.typology.membership as f64,
    },
    Figure {
        key: "project/typology-cluster-ceiling",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And on the cluster against the rest, where the typology scores exactly what one \
                cell scores",
        pinned: 518.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.typology.cluster as f64,
    },
    Figure {
        key: "project/typology-seeded-partition-membership-ceiling",
        owner: "crates/project",
        unit: Unit::Count,
        label: "A k-means started from the typology's own nine centers, on membership",
        pinned: 415.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.seeded.ceilings.membership as f64,
    },
    Figure {
        key: "project/enrollment-cluster-nearest-neighbours-in-the-cluster",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Of the 89, how many have a nearest neighbor on the six profile variables that \
                is also in the cluster -- against 89 of 607 by chance",
        pinned: 31.0,
        tolerance: 0.0,
        compute: |i| {
            i.lost_pupils.neighbours.by_population
                [project::lost_pupils::Population::EnrollmentLoss.index()]
                .0 as f64
        },
    },
    Figure {
        key: "project/nearest-neighbours-agreeing-on-membership",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Districts whose nearest neighbor on the six variables is held if and only if \
                they are, of 607",
        pinned: 449.0,
        tolerance: 0.0,
        compute: |i| i.lost_pupils.neighbours.membership as f64,
    },
    Figure {
        key: "project/nonpublic-support-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What Ohio paid the chartered nonpublic schools through Category 3 in FY2025 \
                — auxiliary services, the administrative cost reimbursement and the mobile unit \
                line, outside the five scholarship programs",
        pinned: 242_688_919.0,
        tolerance: 0.5,
        compute: |i| Nonpublic::nominal(&i.nonpublic.category, 2025),
    },
    Figure {
        key: "project/nonpublic-support-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same three lines as appropriated for FY2027",
        pinned: 250_737_573.0,
        tolerance: 0.5,
        compute: |i| Nonpublic::nominal(&i.nonpublic.category, 2027),
    },
    Figure {
        key: "project/nonpublic-support-real-decline-fy2020-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What Category 3 lost in purchasing power across FY2020-FY2025, in constant \
                FY2025 dollars — a fall, against a nominal rise over the same years",
        pinned: 0.1039,
        tolerance: 0.0005,
        compute: |i| -i.nonpublic.category_growth.1,
    },
    Figure {
        key: "project/nonpublic-support-nominal-growth-fy2020-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And what it gained in cash over the same five years, which is the number a \
                budget document states",
        pinned: 0.1212,
        tolerance: 0.0005,
        compute: |i| i.nonpublic.category_growth.0,
    },
    Figure {
        key: "project/nonpublic-support-against-the-scholarship-channel",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Category 3 in FY2025 as a share of what the four scholarship programs that \
                publish an expenditure paid in 2024-25 — an upper bound, since Jon Peterson's is \
                not published",
        pinned: 0.2448,
        tolerance: 0.0005,
        compute: |i| {
            Nonpublic::nominal(&i.nonpublic.category, 2025) / i.nonpublic.scholarship_expenditure
        },
    },
    Figure {
        key: "project/scholarship-expenditure-2024-25",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The denominator of that ratio: traditional EdChoice, EdChoice Expansion, \
                Cleveland and Autism as the department's 2025 Scholarship Annual Report states \
                them",
        pinned: 991_191_150.12,
        tolerance: 0.005,
        compute: |i| i.nonpublic.scholarship_expenditure,
    },
    Figure {
        key: "project/auxiliary-services-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "GRF 200511 Auxiliary Services, FY2025 actual — the largest of the three lines \
                and the one R.C. 3317.06 governs the uses of",
        pinned: 166_816_769.0,
        tolerance: 0.5,
        compute: |i| Nonpublic::nominal(&i.nonpublic.auxiliary, 2025),
    },
    Figure {
        key: "project/auxiliary-services-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same line as appropriated for FY2027",
        pinned: 172_262_613.0,
        tolerance: 0.5,
        compute: |i| Nonpublic::nominal(&i.nonpublic.auxiliary, 2027),
    },
    Figure {
        key: "project/auxiliary-services-share-of-nonpublic-support",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And its share of Category 3 in FY2025",
        pinned: 0.6874,
        tolerance: 0.0005,
        compute: |i| {
            Nonpublic::nominal(&i.nonpublic.auxiliary, 2025)
                / Nonpublic::nominal(&i.nonpublic.category, 2025)
        },
    },
    Figure {
        key: "project/auxiliary-services-nominal-growth-fy2020-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What auxiliary services gained in cash across FY2020-FY2025",
        pinned: 0.0825,
        tolerance: 0.0005,
        compute: |i| i.nonpublic.auxiliary_growth.0,
    },
    Figure {
        key: "project/auxiliary-services-real-decline-fy2020-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And what it lost in purchasing power over the same years, in constant FY2025 \
                dollars — the line grew by a twelfth and fell by an eighth",
        pinned: 0.1348,
        tolerance: 0.0005,
        compute: |i| -i.nonpublic.auxiliary_growth.1,
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2025 auxiliary services rate R.C. 3317.024(E)(2)(d) produces — the \
                appropriation net of the College Credit Plus earmark over the pupils the \
                department counted in Ohio in October 2024",
        pinned: 913.1,
        tolerance: 0.005,
        compute: |_| {
            project::ledger::nonpublic_support::auxiliary_rate_fy2025()
                .expect("the catalog carries FY2025 and the extract carries October 2024")
        },
    },
    Figure {
        key: "project/auxiliary-services-published-rate-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What LSC publishes as the FY2025 auxiliary services rate per pupil, in both the \
                redbook and the greenbook — the figure the computation above reproduces to ten \
                cents",
        pinned: 913.0,
        tolerance: 0.005,
        compute: |_| project::ledger::nonpublic_support::PUBLISHED_AUXILIARY_RATE_FY2025,
    },
    Figure {
        key: "project/chartered-nonpublic-october-membership-fy2025",
        owner: "crates/project",
        // A `Count`, though the statute calls it an average daily membership. The department
        // publishes this cell as a whole number of children and the extract reads it as written,
        // so there is nothing fractional here to tolerate and an exact comparison is right.
        // `Unit::Pupils` is for the fractional projections, and `a_pupil_figure_is_measured_
        // rather_than_counted` enforces that division.
        unit: Unit::Count,
        label: "Pupils living in Ohio in chartered nonpublic schools, October 2024 — the \
                denominator R.C. 3317.024(E)(2)(d) names, for FY2025",
        pinned: 179_693.0,
        tolerance: 0.0,
        compute: |_| {
            project::ledger::nonpublic_enrolment::membership(2025).expect("October 2024")
        },
    },
    Figure {
        key: "project/chartered-nonpublic-october-enrolment-fy2025",
        owner: "crates/project",
        unit: Unit::Count,
        label: "The same October counting the pupils who live outside Ohio as well — the \
                denominator that gives $905.65 and that nobody publishes a rate on",
        pinned: 181_171.0,
        tolerance: 0.0,
        compute: |_| {
            project::ledger::nonpublic_enrolment::october(2025)
                .and_then(|october| october.published_total)
                .expect("October 2024")
        },
    },
    Figure {
        key: "project/auxiliary-services-implied-membership-fy2025",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "The membership that published rate implies, on the appropriation net of the \
                College Credit Plus earmark — twenty pupils above the 179,693 counted, which is \
                what rounding a rate to the dollar costs",
        pinned: 179_712.76,
        tolerance: 0.5,
        compute: |i| {
            project::ledger::nonpublic_support::implied_membership(
                Nonpublic::nominal(&i.nonpublic.auxiliary, 2025)
                    - project::ledger::nonpublic_support::COLLEGE_CREDIT_PLUS_FY2025,
                project::ledger::nonpublic_support::PUBLISHED_AUXILIARY_RATE_FY2025,
            )
            .expect("a positive rate")
        },
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2017",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2017 auxiliary services quotient over the in-state count the 2014-2019 \
                compilation restates for October 2016 — LSC printed $867",
        pinned: 867.03,
        tolerance: 0.005,
        compute: |_| auxiliary_rate(2017).statutory().expect("the compilation restates FY2017"),
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2017-on-the-annual-file",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same quotient over the in-state figure October 2016\u{2019}s own file states, \
                which is the compilation\u{2019}s total and reproduces nothing LSC printed",
        pinned: 859.32,
        tolerance: 0.005,
        compute: |_| auxiliary_rate(2017).on_the_annual_file.expect("the annual file"),
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2019",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2019 auxiliary services quotient — LSC printed roughly $900",
        pinned: 897.44,
        tolerance: 0.005,
        compute: |_| auxiliary_rate(2019).statutory().expect("an exact October"),
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2021",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2021 auxiliary services quotient — LSC printed $927",
        pinned: 927.18,
        tolerance: 0.005,
        compute: |_| auxiliary_rate(2021).statutory().expect("an exact October"),
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2023",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2023 auxiliary services quotient — LSC printed $927 again, and the quotient \
                rounds to it rather than truncating",
        pinned: 926.52,
        tolerance: 0.005,
        compute: |_| auxiliary_rate(2023).statutory().expect("an exact October"),
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2015-on-the-compilation",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The FY2015 quotient over the compilation\u{2019}s in-state count for October 2014 — \
                a dollar\u{2019}s rounding above the $787 LSC printed, and the one published rate \
                with a point estimate that does not close",
        pinned: 787.55,
        tolerance: 0.005,
        compute: |_| auxiliary_rate(2015).on_the_compilation.expect("the compilation"),
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2013-low",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The lowest FY2013 quotient October 2012\u{2019}s masked building sheet permits",
        pinned: 636.41,
        tolerance: 0.005,
        compute: |_| auxiliary_rate(2013).bound.expect("a building sheet").0,
    },
    Figure {
        key: "project/auxiliary-services-rate-fy2013-high",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And the highest — LSC printed about $710, inside the interval",
        pinned: 825.6,
        tolerance: 0.005,
        compute: |_| auxiliary_rate(2013).bound.expect("a building sheet").1,
    },
    Figure {
        key: "project/auxiliary-services-rate-nominal-growth-fy2017-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What the auxiliary services rate gained in cash per pupil across FY2017-FY2025, \
                the first and last years that close on an exact October",
        pinned: 0.0531,
        tolerance: 0.0005,
        compute: |_| {
            project::auxiliary_rate::rate_growth(2017, 2025)
                .expect("both years close")
                .0
        },
    },
    Figure {
        key: "project/auxiliary-services-rate-real-decline-fy2017-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And what it lost per pupil in constant FY2025 dollars over the same years",
        pinned: 0.2002,
        tolerance: 0.0005,
        compute: |_| {
            -project::auxiliary_rate::rate_growth(2017, 2025)
                .expect("both years close")
                .1
        },
    },
    Figure {
        key: "project/auxiliary-services-nominal-growth-fy2017-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What the auxiliary services line gained in cash across FY2017-FY2025",
        pinned: 0.1187,
        tolerance: 0.0005,
        compute: |_| auxiliary_line_growth(2017, 2025).0,
    },
    Figure {
        key: "project/auxiliary-services-real-decline-fy2017-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And what the line lost in constant FY2025 dollars — five points less than the \
                rate, because the in-state count grew under it",
        pinned: 0.1504,
        tolerance: 0.0005,
        compute: |_| -auxiliary_line_growth(2017, 2025).1,
    },
    Figure {
        key: "project/auxiliary-services-per-pupil-on-the-landscape-count",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the same appropriation gives over the landscape sheet's 2023-24 count — the \
                bound the corpus published before it held the October the statute names, and it \
                missed because the count was a year early",
        pinned: 963.39,
        tolerance: 0.005,
        compute: |i| {
            Nonpublic::nominal(&i.nonpublic.auxiliary, 2025)
                / project::ledger::nonpublic_support::chartered_nonpublic_enrolment()
        },
    },
    Figure {
        key: "project/chartered-nonpublic-enrolment",
        owner: "crates/project",
        // A `Count` rather than `Pupils`, and the contrast with the October membership beside it
        // is the point: the landscape sheet tallies enrolled children and reports a whole number,
        // while an average daily membership is a measurement. That the two agree to the pupil on
        // 2023-24 is the cross-publisher check, not an identity.
        unit: Unit::Count,
        label: "Pupils in Ohio's chartered nonpublic schools, 2023-24, as the department's \
                landscape sheet counts them — exactly what its October 2023 data file states",
        pinned: 173_156.0,
        tolerance: 0.0,
        compute: |_| project::ledger::nonpublic_support::chartered_nonpublic_enrolment(),
    },
    Figure {
        key: "project/chartered-nonpublic-schools-october-2023",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Chartered nonpublic schools in October 2023 — the landscape sheet's 711, and the \
                department's October file states the same",
        pinned: 711.0,
        tolerance: 0.0,
        compute: |_| {
            project::ledger::nonpublic_enrolment::schools(2024).expect("October 2023") as f64
        },
    },
    Figure {
        key: "project/chartered-nonpublic-schools-october-2024",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And in October 2024 — near LSC's greenbook count of 725, which is a later \
                October of this series rather than a disagreement with it",
        pinned: 722.0,
        tolerance: 0.0,
        compute: |_| {
            project::ledger::nonpublic_enrolment::schools(2025).expect("October 2024") as f64
        },
    },
    Figure {
        key: "project/chartered-nonpublic-schools-october-2025",
        owner: "crates/project",
        unit: Unit::Count,
        label: "And in October 2025, the newest the department has published",
        pinned: 749.0,
        tolerance: 0.0,
        compute: |_| {
            project::ledger::nonpublic_enrolment::schools(2026).expect("October 2025") as f64
        },
    },
    Figure {
        key: "project/chartered-nonpublic-octobers-held",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Octobers of chartered nonpublic enrollment the corpus now holds, 1977 through \
                2025 — every one the department has published, with no gap",
        pinned: 49.0,
        tolerance: 0.0,
        compute: |_| {
            project::ledger::nonpublic_enrolment::octobers()
                .iter()
                .filter(|october| october.is_annual())
                .count() as f64
        },
    },
    Figure {
        key: "project/college-credit-plus-earmark-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The College Credit Plus earmark inside auxiliary services, FY2025 actual — the \
                part of the line that is not divided among nonpublic pupils",
        pinned: 2_739_015.0,
        tolerance: 0.5,
        compute: |_| project::ledger::nonpublic_support::COLLEGE_CREDIT_PLUS_FY2025,
    },
    Figure {
        key: "project/auxiliary-services-reimbursement-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "5980 200659 Auxiliary Services Reimbursement, FY2025 actual — the mobile unit \
                line, spent out of a fund that has received no transfer since FY2013",
        pinned: 534_753.0,
        tolerance: 0.5,
        compute: |i| Nonpublic::nominal(&i.nonpublic.reimbursement, 2025),
    },
    Figure {
        key: "project/auxiliary-services-reimbursement-fy2027",
        owner: "crates/project",
        // Its share of the category is 0.22%, and that is not a figure this manifest can carry:
        // a share small enough to be mistaken for its own percentage fits neither unit, and
        // `a_share_cannot_be_confused_with_a_percentage` says so. The two dollar amounts say it
        // anyway — $534,753 against $242.7 million — and both of those are bound.
        unit: Unit::Dollars,
        label: "The mobile unit line as appropriated for FY2027 — a round number, which is what \
                an appropriation looks like when it is sized to a fund balance rather than to a \
                count of anything",
        pinned: 650_000.0,
        tolerance: 0.5,
        compute: |i| Nonpublic::nominal(&i.nonpublic.reimbursement, 2027),
    },
    Figure {
        key: "project/nonpublic-administrative-reimbursement-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "GRF 200532 Nonpublic Administrative Cost Reimbursement, FY2025 actual — what \
                R.C. 3317.063 repaid the schools for the previous year's mandated administrative \
                and clerical costs",
        pinned: 75_337_397.0,
        tolerance: 0.5,
        compute: |i| Nonpublic::nominal(&i.nonpublic.administrative, 2025),
    },
    Figure {
        key: "project/nonpublic-administrative-reimbursement-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The same line as appropriated for FY2027",
        pinned: 77_824_960.0,
        tolerance: 0.5,
        compute: |i| Nonpublic::nominal(&i.nonpublic.administrative, 2027),
    },
    Figure {
        key: "project/nonpublic-administrative-nominal-growth-fy2020-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "What the reimbursement gained in cash across FY2020-FY2025",
        pinned: 0.2108,
        tolerance: 0.0005,
        compute: |i| i.nonpublic.administrative_growth.0,
    },
    Figure {
        key: "project/nonpublic-administrative-real-decline-fy2020-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "And what it lost in purchasing power over the same years — a fall a fifth the \
                depth of auxiliary services', because the rate was raised twice in the window",
        pinned: 0.0323,
        tolerance: 0.0005,
        compute: |i| -i.nonpublic.administrative_growth.1,
    },
    Figure {
        key: "project/nonpublic-administrative-rate-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What the FY2025 appropriation permitted the department to reimburse per student, \
                as LSC states it",
        pinned: 440.0,
        tolerance: 0.005,
        compute: |_| project::ledger::nonpublic_support::PUBLISHED_ADMINISTRATIVE_RATE_FY2025,
    },
    Figure {
        key: "project/nonpublic-administrative-rate-authorized",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "And what the General Assembly authorized per student for FY2024 through FY2027 \
                — the ceiling R.C. 3317.063 pays up to and the appropriation did not reach",
        pinned: 475.0,
        tolerance: 0.005,
        compute: |_| project::ledger::nonpublic_support::AUTHORIZED_ADMINISTRATIVE_RATE,
    },
    Figure {
        key: "project/nonpublic-administrative-rationing-fy2025",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How far below the authorized rate FY2025 was paid — the gap a reimbursement can \
                have and a direct appropriation cannot, because the second sets its rate by \
                dividing",
        pinned: 0.0737,
        tolerance: 0.0005,
        compute: |_| project::ledger::nonpublic_support::rationing_fy2025().1,
    },
    Figure {
        key: "project/nonpublic-administrative-implied-membership-fy2025",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "The membership the $440 implies on its own appropriation — five per cent below \
                what the auxiliary services rate implies, because a reimbursement of actual \
                costs against a ceiling is not a quotient and its denominator is not a count",
        pinned: 171_221.36,
        tolerance: 0.5,
        compute: |i| {
            project::ledger::nonpublic_support::implied_membership(
                Nonpublic::nominal(&i.nonpublic.administrative, 2025),
                project::ledger::nonpublic_support::PUBLISHED_ADMINISTRATIVE_RATE_FY2025,
            )
            .expect("a positive rate")
        },
    },
    Figure {
        key: "project/scholarship-share-of-the-sector-fy2017-floor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The least share of the in-state chartered nonpublic October count the FY2017 \
                scholarships could be, counting only the three programmes that pay a school",
        pinned: 0.2188,
        tolerance: 0.0005,
        compute: |_| {
            project::scholarship::participation::share(FiscalYear(2017))
                .expect("every chart draws FY2017 and its October is published")
                .share
                .0
        },
    },
    Figure {
        key: "project/scholarship-share-of-the-sector-fy2017-ceiling",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The most it could be, counting all five programmes",
        pinned: 0.2694,
        tolerance: 0.0005,
        compute: |_| {
            project::scholarship::participation::share(FiscalYear(2017))
                .expect("every chart draws FY2017 and its October is published")
                .share
                .1
        },
    },
    Figure {
        key: "project/scholarship-share-of-the-sector-fy2024-floor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The least share in FY2024, the universal expansion\u{2019}s first year",
        pinned: 0.7986,
        tolerance: 0.0005,
        compute: |_| {
            project::scholarship::participation::share(FiscalYear(2024))
                .expect("every chart draws FY2024 and its October is published")
                .share
                .0
        },
    },
    Figure {
        key: "project/scholarship-share-of-the-sector-fy2025-floor",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The least share in FY2025",
        pinned: 0.8448,
        tolerance: 0.0005,
        compute: |_| {
            project::scholarship::participation::share(FiscalYear(2025))
                .expect("every chart draws FY2025 and its October is published")
                .share
                .0
        },
    },
    Figure {
        key: "project/scholarship-share-of-the-sector-fy2025-ceiling",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The most share in FY2025",
        pinned: 0.9278,
        tolerance: 0.0005,
        compute: |_| {
            project::scholarship::participation::share(FiscalYear(2025))
                .expect("every chart draws FY2025 and its October is published")
                .share
                .1
        },
    },
    Figure {
        key: "project/school-bound-scholarship-least-growth-fy2017-fy2025",
        owner: "crates/project",
        unit: Unit::Pupils,
        label: "The least the three school-bound scholarships grew from FY2017 to FY2025, read \
                off the report\u{2019}s charts at a tenth of a point",
        pinned: 114_421.9,
        tolerance: 0.5,
        compute: |_| {
            project::scholarship::participation::least_school_bound_growth(
                FiscalYear(2017),
                FiscalYear(2025),
            )
            .expect("both years are drawn")
        },
    },
    Figure {
        key: "project/nonpublic-in-state-growth-fy2017-fy2025",
        owner: "crates/project",
        unit: Unit::Count,
        label: "What the in-state chartered nonpublic October count the auxiliary rate divides \
                by grew by over the same years",
        pinned: 9_792.0,
        tolerance: 0.0,
        compute: |_| {
            project::ledger::nonpublic_enrolment::statutory_membership(2025).expect("counted")
                - project::ledger::nonpublic_enrolment::statutory_membership(2017)
                    .expect("restated")
        },
    },    Figure {
        key: "project/eans-actual-fy2022",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "3HQ0 200651 Emergency Assistance to Non-Public Schools, FY2022 actual — federal money, never part of Category 3",
        pinned: 55_331_436.0,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::eans(FiscalYear(2025))
                .iter()
                .find(|year| year.fiscal_year == 2022)
                .expect("EANS spent in FY2022")
                .nominal
        },
    },
    Figure {
        key: "project/eans-actual-fy2023",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "3HQ0 200651 Emergency Assistance to Non-Public Schools, FY2023 actual — federal money, never part of Category 3",
        pinned: 95_051_480.0,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::eans(FiscalYear(2025))
                .iter()
                .find(|year| year.fiscal_year == 2023)
                .expect("EANS spent in FY2023")
                .nominal
        },
    },
    Figure {
        key: "project/eans-actual-fy2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "3HQ0 200651 Emergency Assistance to Non-Public Schools, FY2024 actual — federal money, never part of Category 3",
        pinned: 86_446_473.0,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::eans(FiscalYear(2025))
                .iter()
                .find(|year| year.fiscal_year == 2024)
                .expect("EANS spent in FY2024")
                .nominal
        },
    },
    Figure {
        key: "project/eans-actual-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "3HQ0 200651 Emergency Assistance to Non-Public Schools, FY2025 actual — federal money, never part of Category 3",
        pinned: 48_578_449.0,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::eans(FiscalYear(2025))
                .iter()
                .find(|year| year.fiscal_year == 2025)
                .expect("EANS spent in FY2025")
                .nominal
        },
    },
    Figure {
        key: "project/eans-actual-fy2026",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "3HQ0 200651 Emergency Assistance to Non-Public Schools, FY2026 actual — the year after the corpus had the grant ending",
        pinned: 11_997_022.0,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::eans(FiscalYear(2025))
                .iter()
                .find(|year| year.fiscal_year == 2026)
                .expect("EANS spent in FY2026")
                .nominal
        },
    },
    Figure {
        key: "project/eans-total",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Everything EANS spent, FY2022 through FY2026, nominal — more than Category 3 spent in FY2026, its largest year",
        pinned: 297_404_860.0,
        tolerance: 0.5,
        compute: |_| project::ledger::nonpublic_federal::eans_total(),
    },
    Figure {
        key: "project/eans-adjusted-fy2023",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "EANS's adjusted appropriation for FY2023, as the 2022 edition states it — the enacted figure was zero",
        pinned: 254_755_326.0,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::eans_adjusted()
                .iter()
                .find(|(fiscal_year, _, _)| *fiscal_year == 2023)
                .expect("adjusted in FY2023")
                .2
        },
    },
    Figure {
        key: "project/eans-adjusted-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "EANS's adjusted appropriation for FY2025, as the 2024 edition states it — the enacted figure was zero",
        pinned: 64_585_482.0,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::eans_adjusted()
                .iter()
                .find(|(fiscal_year, _, _)| *fiscal_year == 2025)
                .expect("adjusted in FY2025")
                .2
        },
    },
    Figure {
        key: "project/eans-against-category-three",
        owner: "crates/project",
        unit: Unit::Share,
        label: "EANS as a fraction of Category 3 over the same five years, FY2022 through FY2026, \
                both nominal — a comparison of size, never a sum",
        pinned: 0.251,
        tolerance: 0.0005,
        compute: |_| {
            let years = project::ledger::nonpublic_federal::against_category_three();
            years.iter().map(|year| year.eans).sum::<f64>()
                / years.iter().map(|year| year.category_three).sum::<f64>()
        },
    },
    Figure {
        key: "project/idea-proportionate-share-fy2021",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The IDEA Part B proportionate share for parentally placed nonpublic pupils, FY2021, summed over the department's final allocations",
        pinned: 15_174_643.47,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::idea_part_b()
                .iter()
                .find(|year| year.fiscal_year == 2021)
                .expect("FY2021 allocations")
                .proportionate_share
        },
    },
    Figure {
        key: "project/idea-proportionate-share-fy2022",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The IDEA Part B proportionate share for parentally placed nonpublic pupils, FY2022, summed over the department's final allocations",
        pinned: 15_560_688.50,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::idea_part_b()
                .iter()
                .find(|year| year.fiscal_year == 2022)
                .expect("FY2022 allocations")
                .proportionate_share
        },
    },
    Figure {
        key: "project/idea-proportionate-share-fy2023",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The IDEA Part B proportionate share for parentally placed nonpublic pupils, FY2023, summed over the department's final allocations",
        pinned: 16_267_189.29,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::idea_part_b()
                .iter()
                .find(|year| year.fiscal_year == 2023)
                .expect("FY2023 allocations")
                .proportionate_share
        },
    },
    Figure {
        key: "project/idea-proportionate-share-fy2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The IDEA Part B proportionate share for parentally placed nonpublic pupils, FY2024, summed over the department's final allocations",
        pinned: 16_433_446.71,
        tolerance: 0.5,
        compute: |_| {
            project::ledger::nonpublic_federal::idea_part_b()
                .iter()
                .find(|year| year.fiscal_year == 2024)
                .expect("FY2024 allocations")
                .proportionate_share
        },
    },
    Figure {
        key: "project/idea-proportionate-share-rate-fy2024",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The FY2024 proportionate share as a fraction of the school-age allocation",
        pinned: 0.0365,
        tolerance: 0.00005,
        compute: |_| {
            project::ledger::nonpublic_federal::idea_part_b()
                .iter()
                .find(|year| year.fiscal_year == 2024)
                .expect("FY2024 allocations")
                .share()
        },
    },
    Figure {
        key: "project/idea-sharing-agencies-fy2024",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Agencies that owed a proportionate share above zero in FY2024",
        pinned: 232.0,
        tolerance: 0.0,
        compute: |_| {
            project::ledger::nonpublic_federal::idea_part_b()
                .iter()
                .find(|year| year.fiscal_year == 2024)
                .expect("FY2024 allocations")
                .sharing_agencies as f64
        },
    },
    Figure {
        key: "project/idea-nonpublic-swd-fy2024",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Nonpublic students with disabilities the FY2024 allocations count, none suppressed",
        pinned: 10_245.0,
        tolerance: 0.0,
        compute: |_| {
            f64::from(
                project::ledger::nonpublic_federal::idea_part_b()
                    .iter()
                    .find(|year| year.fiscal_year == 2024)
                    .expect("FY2024 allocations")
                    .nonpublic_swd,
            )
        },
    },
    Figure {
        key: "project/donation-credit-claimed-ty2021",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "R.C. 5747.73 scholarship donation credit claimed on tax year 2021 returns, Y-1 Total row — as claimed, before application to liability",
        pinned: 268_616.0,
        tolerance: 0.5,
        compute: |_| {
            project::donation_credit::total(2021)
                .and_then(|total| total.claimed)
                .expect("a TY2021 total")
        },
    },
    Figure {
        key: "project/donation-credit-claimed-ty2022",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "R.C. 5747.73 scholarship donation credit claimed on tax year 2022 returns, Y-1 Total row — as claimed, before application to liability",
        pinned: 11_924_685.0,
        tolerance: 0.5,
        compute: |_| {
            project::donation_credit::total(2022)
                .and_then(|total| total.claimed)
                .expect("a TY2022 total")
        },
    },
    Figure {
        key: "project/donation-credit-claimed-ty2023",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "R.C. 5747.73 scholarship donation credit claimed on tax year 2023 returns, Y-1 Total row — as claimed, before application to liability",
        pinned: 26_808_131.10,
        tolerance: 0.5,
        compute: |_| {
            project::donation_credit::total(2023)
                .and_then(|total| total.claimed)
                .expect("a TY2023 total")
        },
    },
    Figure {
        key: "project/donation-credit-claimed-ty2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "R.C. 5747.73 scholarship donation credit claimed on tax year 2024 returns, Y-1 Total row — as claimed, before application to liability",
        pinned: 35_509_908.41,
        tolerance: 0.5,
        compute: |_| {
            project::donation_credit::total(2024)
                .and_then(|total| total.claimed)
                .expect("a TY2024 total")
        },
    },
    Figure {
        key: "project/donation-credit-returns-ty2024",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Tax year 2024 returns claiming the R.C. 5747.73 credit, Y-1 Total row",
        pinned: 30_584.0,
        tolerance: 0.0,
        compute: |_| {
            f64::from(
                project::donation_credit::total(2024)
                    .and_then(|total| total.returns)
                    .expect("a TY2024 total"),
            )
        },
    },
    Figure {
        key: "project/donation-credit-average-ty2022",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Average R.C. 5747.73 claim per return in tax year 2022, over the $750 single cap then in the statute",
        pinned: 1_091.30,
        tolerance: 0.5,
        compute: |_| project::donation_credit::average_claim(2022).expect("TY2022"),
    },
    Figure {
        key: "project/donation-credit-estimate-2024-25-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The Tax Expenditure Report's 2024-25 edition estimate of the R.C. 5747.73 credit for FY2025 — an estimate, never a cost",
        pinned: 50_500_000.0,
        tolerance: 0.5,
        compute: |_| project::donation_credit::estimate("2024-25", 2025).expect("an estimate") * 1e6,
    },
    Figure {
        key: "project/donation-credit-estimate-2026-27-fy2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The Tax Expenditure Report's 2026-27 edition estimate of the R.C. 5747.73 credit for FY2024 — an estimate, never a cost",
        pinned: 21_000_000.0,
        tolerance: 0.5,
        compute: |_| project::donation_credit::estimate("2026-27", 2024).expect("an estimate") * 1e6,
    },
    Figure {
        key: "project/donation-credit-estimate-2026-27-fy2027",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The Tax Expenditure Report's 2026-27 edition estimate of the R.C. 5747.73 credit for FY2027 — an estimate, never a cost",
        pinned: 25_500_000.0,
        tolerance: 0.5,
        compute: |_| project::donation_credit::estimate("2026-27", 2027).expect("an estimate") * 1e6,
    },
    Figure {
        key: "project/sgo-certified-2026-10-05",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Scholarship granting organizations whose Attorney General certification held on 2026-10-05, distinct by EIN",
        pinned: 81.0,
        tolerance: 0.0,
        compute: |_| {
            project::donation_credit::certified_on(project::donation_credit::RETRIEVED) as f64
        },
    },
    Figure {
        key: "project/sgo-ever-certified",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Scholarship granting organizations ever on the Attorney General's list, distinct by EIN, as read on 2026-10-05",
        pinned: 89.0,
        tolerance: 0.0,
        compute: |_| project::donation_credit::ever_certified() as f64,
    },
    Figure {
        key: "project/autism-ceiling-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The Autism Scholarship ceiling in force in FY2025, the year the annual report \
                measures \u{2014} not the $34,000 the vendored statute carries, which is H.B. 96\u{2019}s",
        pinned: 32_445.0,
        tolerance: 0.005,
        compute: |_| {
            use project::scholarship::ceilings::{ceiling, Programme};
            ceiling(Programme::Autism, FiscalYear(2025)).expect("H.B. 110 set FY2025's")
        },
    },
    Figure {
        key: "project/autism-average-share-of-fy2025-ceiling",
        owner: "crates/project",
        unit: Unit::Share,
        label: "The FY2025 average Autism award as a share of the FY2025 ceiling",
        pinned: 0.819_814_455_231_931,
        tolerance: 0.000_1,
        compute: |_| {
            use project::scholarship::ceilings::{ceiling, Programme};
            let average = project::scholarship::report::programmes()["autism"]
                .published_average
                .expect("the report prints autism\u{2019}s average");
            average / ceiling(Programme::Autism, FiscalYear(2025)).expect("H.B. 110 set FY2025's")
        },
    },
    Figure {
        key: "project/autism-ceiling-hb96-rise",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "What H.B. 96 added to the Autism ceiling, by amendment, for FY2026 and FY2027",
        pinned: 1_555.0,
        tolerance: 0.005,
        compute: |_| {
            use project::scholarship::ceilings::{ceiling, Programme};
            ceiling(Programme::Autism, FiscalYear(2026)).expect("H.B. 96 set FY2026's")
                - ceiling(Programme::Autism, FiscalYear(2025)).expect("H.B. 110 set FY2025's")
        },
    },
    Figure {
        key: "project/jpsn-ceiling-fy2025",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "The Jon Peterson ceiling in force in FY2025, set by H.B. 33 and level with the \
                Autism ceiling that year",
        pinned: 32_445.0,
        tolerance: 0.005,
        compute: |_| {
            use project::scholarship::ceilings::{ceiling, Programme};
            ceiling(Programme::JonPeterson, FiscalYear(2025)).expect("H.B. 33 set FY2025's")
        },
    },
    Figure {
        key: "project/jpsn-hb96-maximum-rise",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How much H.B. 96 raised every Jon Peterson effective maximum, FY2025 to FY2026 \
                \u{2014} the same at all six categories",
        pinned: 0.047_991_653_625_456_54,
        tolerance: 0.000_01,
        compute: |_| {
            project::scholarship::ceilings::jpsn_rise(FiscalYear(2025), FiscalYear(2026))
                .expect("LSC prints both years")[0]
        },
    },
    Figure {
        key: "project/jpsn-hb96-category-one-amount-rise",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How much the category one amount rose under H.B. 96 \u{2014} the base held flat, \
                so the amount carried the whole of a uniform rise in the maximum",
        pinned: 0.192_066_805_845_511_5,
        tolerance: 0.000_1,
        compute: |_| {
            let before = project::scholarship::ceilings::jpsn_supplements(FiscalYear(2025))
                .expect("LSC prints FY2025");
            let after = project::scholarship::ceilings::jpsn_supplements(FiscalYear(2026))
                .expect("LSC prints FY2026");
            after[0].expect("uncapped") / before[0].expect("uncapped") - 1.0
        },
    },
    Figure {
        key: "project/jpsn-hb96-category-five-amount-rise",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How much the category five amount rose under H.B. 96, the least of the five \
                uncapped categories",
        pinned: 0.064_301_552_106_430_07,
        tolerance: 0.000_1,
        compute: |_| {
            let before = project::scholarship::ceilings::jpsn_supplements(FiscalYear(2025))
                .expect("LSC prints FY2025");
            let after = project::scholarship::ceilings::jpsn_supplements(FiscalYear(2026))
                .expect("LSC prints FY2026");
            after[4].expect("uncapped") / before[4].expect("uncapped") - 1.0
        },
    },
    Figure {
        key: "project/jpsn-hb33-fy2024-maximum-rise",
        owner: "crates/project",
        unit: Unit::Share,
        label: "How much H.B. 33 raised the Jon Peterson maxima from FY2023 to FY2024 \
                \u{2014} the year the department\u{2019}s FY2023 edition makes look flat",
        pinned: 0.120_987_963_891_675_1,
        tolerance: 0.000_1,
        compute: |_| {
            project::scholarship::ceilings::jpsn_rise(FiscalYear(2023), FiscalYear(2024))
                .expect("LSC prints both years")[0]
        },
    },
    // `revenue-stream/bond-levy` and `revenue-stream/levy-renewal`: R.C. 133.06's limits and
    // what H.B. 96 struck from R.C. 5705.21, read from the committed sections.
    Figure {
        key: "project/rc-133-06-total-limit",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Net indebtedness a school district may incur in all, as a share of tax \
                valuation, R.C. 133.06(B)",
        pinned: 0.09,
        tolerance: 0.000_05,
        compute: |_| project::levy::total_limit(),
    },
    Figure {
        key: "project/rc-133-06-consent-threshold",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Net indebtedness above which a bond question needs state consent to reach the \
                ballot, as a share of tax valuation, R.C. 133.06(C)",
        pinned: 0.04,
        tolerance: 0.000_05,
        compute: |_| project::levy::consent_threshold(),
    },
    Figure {
        key: "project/rc-5705-21-renew-and-increase-sentences-before-hb96",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Renewal sentences of R.C. 5705.21 allowing an increase, April 9, 2025 version",
        pinned: 2.0,
        tolerance: 0.0,
        compute: |_| project::levy::renew_and_increase_sentences_before_hb96() as f64,
    },
    Figure {
        key: "project/rc-5705-194-term-ceiling-years",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Most years an emergency levy may run, R.C. 5705.194",
        pinned: 5.0,
        tolerance: 0.0,
        compute: |_| project::levy::term_ceiling_years("5705.194").map_or(f64::NAN, |y| y as f64),
    },
    Figure {
        key: "project/rc-5705-21-term-ceiling-years",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Most years a school levy may run when it is not for current expenses or general \
                permanent improvements, R.C. 5705.21(A)",
        pinned: 5.0,
        tolerance: 0.0,
        compute: |_| project::levy::term_ceiling_years("5705.21").map_or(f64::NAN, |y| y as f64),
    },
    Figure {
        key: "project/rc-5705-199-anticipation-note-share",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Share of a substitute levy's first-year proceeds a board may borrow against in \
                anticipation notes, R.C. 5705.199(D)",
        pinned: 0.5,
        tolerance: 0.000_05,
        compute: |_| project::levy::anticipation_note_share("5705.199").unwrap_or(f64::NAN),
    },
    // `revenue-stream/capital-finance-without-a-vote`: the unvoted routes to a building, read
    // from R.C. 3313.372, 3313.375, 133.06(G) and 9.17.
    Figure {
        key: "project/rc-3313-372-term-years",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Most years an energy conservation installment contract may run, R.C. \
                3313.372(B)(2)",
        pinned: 15.0,
        tolerance: 0.0,
        compute: |_| project::capital::energy_contract_term_years().map_or(f64::NAN, |y| y as f64),
    },
    Figure {
        key: "project/rc-3313-372-measures",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Energy conservation measures R.C. 3313.372(A) enumerates, H.B. 15 version",
        pinned: 10.0,
        tolerance: 0.0,
        compute: |_| project::capital::energy_measures_in_force() as f64,
    },
    Figure {
        key: "project/rc-3313-372-measures-before-hb15",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Energy conservation measures R.C. 3313.372(A) enumerated, September 29, 2017 \
                version",
        pinned: 9.0,
        tolerance: 0.0,
        compute: |_| project::capital::energy_measures_before_hb15() as f64,
    },
    Figure {
        key: "project/rc-3313-375-term-ceiling-years",
        owner: "crates/project",
        unit: Unit::Count,
        label: "Most years a lease-purchase agreement may run, R.C. 3313.375(A)",
        pinned: 30.0,
        tolerance: 0.0,
        compute: |_| {
            project::capital::lease_purchase_term_ceiling_years().map_or(f64::NAN, |y| y as f64)
        },
    },
    Figure {
        key: "project/rc-9-17-bidding-threshold-2024",
        owner: "crates/project",
        unit: Unit::Dollars,
        label: "Competitive bidding threshold through calendar year 2024, R.C. 9.17(A)(1)",
        pinned: 75_000.0,
        tolerance: 0.0,
        compute: |_| project::capital::bidding_threshold_through_2024().map_or(f64::NAN, |d| d as f64),
    },
    Figure {
        key: "project/rc-9-17-escalator",
        owner: "crates/project",
        unit: Unit::Share,
        label: "Yearly increase in the competitive bidding threshold after 2024, R.C. 9.17(A)(2)",
        pinned: 0.03,
        tolerance: 0.000_05,
        compute: |_| project::capital::bidding_threshold_escalator().unwrap_or(f64::NAN),
    },
    Figure {
        key: "dispersion/median-debt-capacity-per-pupil-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "R.C. 133.06(B)'s limit applied to the median district's taxable value per \
                pupil, Table SD-1, TY2024",
        pinned: 22_614.406_839,
        tolerance: 0.5,
        compute: |_| median_value_per_pupil(2024) * project::levy::total_limit(),
    },
    // The unvoted limit is one-tenth of one per cent, too small a share for the manifest's
    // percentage guard, so it is bound through what it buys.
    Figure {
        key: "dispersion/median-unvoted-debt-capacity-per-pupil-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "R.C. 133.06(A)'s unvoted limit applied to the median district's taxable value \
                per pupil, Table SD-1, TY2024",
        pinned: 251.271_187_1,
        tolerance: 0.5,
        compute: |_| median_value_per_pupil(2024) * project::levy::unvoted_limit(),
    },
    // R.C. 3313.372(D)'s and 133.06(G)(3)'s limits, one per cent and nine-tenths of one, are
    // too small for the manifest's percentage guard as well, and are bound the same way.
    Figure {
        key: "dispersion/median-energy-securities-capacity-per-pupil-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "R.C. 133.06(G)(3)'s energy securities limit applied to the median district's \
                taxable value per pupil, Table SD-1, TY2024",
        pinned: 2_261.440_684,
        tolerance: 0.5,
        compute: |_| {
            median_value_per_pupil(2024)
                * project::capital::energy_securities_principal_limit().unwrap_or(f64::NAN)
        },
    },
    Figure {
        key: "dispersion/median-energy-unvoted-debt-capacity-per-pupil-ty2024",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "R.C. 3313.372(D)'s unvoted ceiling applied to the median district's taxable \
                value per pupil, Table SD-1, TY2024",
        pinned: 2_512.711_871,
        tolerance: 0.5,
        compute: |_| {
            median_value_per_pupil(2024)
                * project::capital::energy_notes_unvoted_ceiling().unwrap_or(f64::NAN)
        },
    },
    // The Classroom Facilities Assistance Program's share rule (#790): R.C. 3318.01(K) read
    // against the Commission's FY2025 equity list, which governs FY2026 approvals.
    Figure {
        key: "dispersion/cfap-districts-at-the-cap-fy2025",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts on the FY2025 equity list whose required percentage is the capped \
                ninety-five",
        pinned: 37.0,
        tolerance: 0.0,
        compute: |_| dispersion::equity_rank::at_cap(2025) as f64,
    },
    Figure {
        key: "dispersion/cfap-districts-the-cap-lowers-fy2025",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "Districts on the FY2025 equity list whose percentile is above ninety-five, so \
                that the cap lowers their share",
        pinned: 31.0,
        tolerance: 0.0,
        compute: |_| dispersion::equity_rank::lowered_by_cap(2025) as f64,
    },
    Figure {
        key: "dispersion/cfap-share-at-rank-307",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "The required percentage at rank 307 of 609, the rank the Commission\u{2019}s \
                status edition calls a fifty-fifty split",
        pinned: 0.51,
        tolerance: 0.000_5,
        compute: |_| {
            let (rank, _) = dispersion::equity_rank::worked_example();
            let n = dispersion::equity_rank::status_total();
            f64::from(dispersion::equity_rank::required_percent(rank, n)) / 100.0
        },
    },
    Figure {
        key: "dispersion/cfap-new-philadelphia-share-fy2025",
        owner: "crates/dispersion",
        unit: Unit::Share,
        label: "New Philadelphia City\u{2019}s required percentage on the FY2025 equity list, \
                rank 271",
        pinned: 0.45,
        tolerance: 0.000_5,
        compute: |_| {
            let list = dispersion::equity_rank::districts(2025);
            dispersion::equity_rank::rank_of(2025, "New Philadelphia City SD", "Tuscarawas")
                .map_or(f64::NAN, |rank| {
                    f64::from(dispersion::equity_rank::required_percent(rank, list)) / 100.0
                })
        },
    },
    Figure {
        key: "dispersion/cfap-new-philadelphia-rank-fy2026",
        owner: "crates/dispersion",
        unit: Unit::Count,
        label: "New Philadelphia City\u{2019}s FY2026 rank, as the status edition prints it \
                beside its program status",
        pinned: 269.0,
        tolerance: 0.0,
        compute: |_| {
            dispersion::equity_rank::fy2026_rank("New Philadelphia City SD", "Tuscarawas")
                .map_or(f64::NAN, f64::from)
        },
    },
    Figure {
        key: "dispersion/fcc-project-support-fy2026",
        owner: "crates/dispersion",
        unit: Unit::Dollars,
        label: "H.B. 96\u{2019}s one-time appropriation to ALI 230647, Project Support, FY2026",
        pinned: 20_000_000.0,
        tolerance: 0.5,
        compute: |_| dispersion::equity_rank::project_support_fy2026() as f64,
    },
];

/// The median district's published taxable value per pupil, Table SD-1.
fn median_value_per_pupil(tax_year: u16) -> f64 {
    let per_pupil = dispersion::sd1::rows()
        .into_iter()
        .filter(|row| row.tax_year == tax_year)
        .filter_map(|row| row.value_per_pupil);
    median_interpolated(per_pupil).unwrap_or(f64::NAN)
}

/// The same band on enrolled ADM, which is the statistic the unweighted one was read as.
///
/// Kept beside [`band`] rather than replacing it: a quartile mean over districts is a dispersion
/// statistic and is supposed to be unweighted. What it cannot do is answer a question about
/// pupils, and "the rate holds" was answering one. See
/// [`dispersion::ohio_panel::equalization_by_year`].
fn weighted_band(i: &Inputs) -> (f64, f64) {
    let shares: Vec<f64> = i
        .equalization
        .iter()
        .filter(|(year, _)| (2012..=2024).contains(*year))
        .map(|(_, e)| e.weighted_state_share())
        .collect();
    (
        shares.iter().copied().fold(f64::MAX, f64::min),
        shares.iter().copied().fold(f64::MIN, f64::max),
    )
}
