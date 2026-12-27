/**
 * The shape of `data/bundle.json`, as `crates/bundle` writes it — and the single definition of it.
 *
 * # Why this replaced a hand-written interface
 *
 * These types used to be an `interface Bundle` in `types.ts`, and `loadFeed` did
 * `JSON.parse(raw) as Bundle`. A cast is not a check: if the Rust renamed a field, dropped one, or
 * changed a number to a string, nothing anywhere noticed. The feed would parse, the types would
 * agree, and 609 pages would render `undefined` and `NaN` — quietly, because a missing number
 * formats as an em dash and an em dash looks deliberate.
 *
 * Now the shape is declared once, in zod, and the TypeScript types are inferred from it. The
 * build *parses* rather than casts, so a feed that does not match stops the build.
 *
 * # Why the objects are strict
 *
 * `.strict()` rejects unknown keys, which sounds unhelpful — a new field in the Rust is not an
 * error in itself. It is here, because this file is a hand-maintained mirror of a Rust struct and
 * the only failure that matters is the two drifting apart. A field appearing that this does not
 * know about is exactly that signal, arriving at the moment it is cheap to act on. The contract
 * version catches deliberate breaks; strictness catches the accidental ones.
 *
 * # Where the real authority is
 *
 * Still the Rust. This is a mirror with a tripwire on it, not a source of truth: `CONTRACT_VERSION`
 * in `crates/bundle` is what declares a breaking change, CI diffs the committed feed against a
 * freshly generated one, and the checkpoints in the feed are what prove the *arithmetic* agrees.
 * This layer only proves the *shape* does.
 */

import { z } from "astro/zod";

/**
 * A number.
 *
 * No `.finite()`: zod 4 rejects `NaN` and `Infinity` from `z.number()` already, and asking twice
 * is deprecated. The guard those would have provided — a non-number reaching a formatter as a
 * quantity — is still in force.
 */
const num = z.number();
/** A number the feed may legitimately not have for a district. */
const maybeNum = z.number().nullable();

/**
 * The outcome side of a district, where the report card covers it.
 *
 * Two spending figures because the choice of divisor is the corpus's central finding about this
 * data: `per_equivalent_pupil` divides by a need-weighted count and is the department's published
 * number, `per_enrolled_pupil` divides by the headcount. Against an outcome that is itself driven
 * by composition, the first is substantially a composition proxy.
 *
 * `economically_disadvantaged` is the report card's, which is top-coded by community eligibility.
 * The untop-coded share is `District.economically_disadvantaged`.
 *
 * Both are **fractions**, as every share in this feed is. They were not always: the report card
 * publishes 0 to 100 and the bundle passed that through until contract `35.0.0`, so two fields of
 * the same name sat in one document 100× apart, both `maybeNum` and neither saying which it was.
 * `sharesAreFractions` in `tests/unit/schema.spec.ts` is what keeps that from coming back.
 */
const DistrictOutcomeSchema = z
  .object({
    /** Ohio's attainment-level measure, 2024-25. */
    performance_index: maybeNum,
    performance_index_prior: maybeNum,
    performance_index_earliest: maybeNum,
    /** Ohio's growth measure, already a three-year average as published. */
    progress_effect_size: maybeNum,
    /**
     * The same measure over one year, which the department publishes alongside it.
     *
     * Carried so the smoothing is a visible choice. The two agree wherever agreement means
     * anything: of the 534 districts printing non-zero on both, 44 point opposite ways and none
     * of those has both magnitudes above 0.05. Every disagreement is a district sitting on zero.
     */
    progress_effect_size_one_year: maybeNum,
    per_enrolled_pupil: maybeNum,
    per_equivalent_pupil: maybeNum,
    /** The federal part of `per_equivalent_pupil`. The two parts add to the whole. */
    per_equivalent_pupil_federal: maybeNum,
    per_equivalent_pupil_state_local: maybeNum,
    economically_disadvantaged: maybeNum,
    english_learner: maybeNum,
    students_with_disabilities: maybeNum,
  })
  .strict();

/**
 * Statewide relationships between funding and outcomes.
 *
 * Every field is a correlation and none identifies an effect. The raw and controlled guarantee
 * figures are both present because showing one without the other states a confound as a finding.
 */
const OutcomeStatewideSchema = z
  .object({
    districts: z.number().int().nonnegative(),
    poverty_vs_performance: num,
    guarantee_vs_performance: num,
    guarantee_vs_performance_controlled: num,
    spending_vs_growth_controlled: num,
    weighted_spending_vs_performance: num,
    enrolled_spending_vs_performance: num,
    median_performance_on_guarantee: num,
    median_performance_on_formula: num,
    /** Federal money as a share of operating spending: the median, the maximum, and the tail. */
    median_federal_share: num,
    max_federal_share: num,
    federal_share_above_tenth: z.number().int().nonnegative(),
    /** Federal share against attainment, holding poverty constant — and the raw figure beside it. */
    federal_share_vs_performance: num,
    federal_share_vs_performance_raw: num,
    /**
     * Districts whose two growth measures print non-zero values pointing opposite ways.
     *
     * Over `growth_measures_determinate`, not over all districts: a printed `0.00` covers
     * anything in (-0.005, 0.005) and has no sign to disagree about. Counting those as negative
     * turns 44 into 76, which is the first number this site computed and nearly published.
     */
    growth_measures_disagree: z.number().int().nonnegative(),
    growth_measures_determinate: z.number().int().nonnegative(),
    /** Of the disagreements, those where both magnitudes exceed 0.05. It is zero. */
    growth_measures_disagree_materially: z.number().int().nonnegative(),
    growth_measure_agreement: num,
  })
  .strict();

/** One closed fiscal year of a district's general fund. Audited actuals. */
/**
 * One fiscal year of the gross casino revenue county student fund.
 *
 * Two fields and no third. There is no per-pupil figure here and none should be computed from the
 * rest of the record: the fund is apportioned on the count R.C. 5753.11 defines — county-resident
 * students including community, STEM and joint vocational enrolment, dual-enrolled pupils counted
 * twice — which is a fifth pupil denominator and a partition of nothing. Dividing it by `adm` or
 * `categorical_adm` gives a number that reads as comparable to the ones beside it and is not.
 */
const CasinoYearSchema = z
  .object({
    /** State fiscal year of the two payments, January and August, summed. */
    fiscal_year: z.number().int(),
    amount: num,
  })
  .strict();

/** One district's buildings on the EdChoice designated list, and how many are designated. */
const DesignatedSchema = z
  .object({
    /** Buildings the list carries for this district, designated or not. */
    listed: z.number().int().nonnegative(),
    /** Of those, the ones whose students may claim a traditional EdChoice scholarship. */
    designated: z.number().int().nonnegative(),
  })
  .strict();

/**
 * One chartered nonpublic school placed in a district, at the latest October.
 *
 * `floor` and `ceiling` are equal where the count is exact. Where they differ the department
 * masked `censored` small cells and the count lies between them; a page must not print either end
 * as the count.
 */
const NonpublicSchoolSchema = z
  .object({
    irn: z.string().regex(/^\d{6}$/),
    name: z.string().min(1),
    floor: z.number().nonnegative(),
    ceiling: z.number().nonnegative(),
    censored: z.number().int().nonnegative(),
  })
  .strict();

/**
 * One closed fiscal year of a district's general fund.
 *
 * Every amount is `maybeNum`, and `null` means the five-year forecast filing carried no such
 * line — which is not zero. One district in 660 is affected (Toronto City, IRN 044917, whose
 * FY2023 filing omits lines 5.050, 7.010 and 7.020), and until contract `38.0.0` it was written
 * as `0` and published $0 of spending and $0 of cash against $9.86M of revenue for three years.
 * A page must drop a `null` from an aggregate rather than add it, and say the figure is absent
 * rather than draw it at the axis.
 */
const FinanceYearSchema = z
  .object({
    fiscal_year: z.number().int(),
    /** Unrestricted grants-in-aid: state foundation money as the district books it. */
    state_aid: maybeNum,
    /** Property tax plus income tax — the local levy yield actually collected. */
    local_tax: maybeNum,
    total_revenue: maybeNum,
    total_expenditure: maybeNum,
    /** Cash balance at 30 June. What the district holds. */
    ending_cash: maybeNum,
  })
  .strict();

/**
 * The base cost build-up: all twenty-two elements of R.C. 3317.011, for one district.
 *
 * The only figures in this feed that this repository *computes* rather than reads. Everything else
 * per-district is the department's published model passed through; these come from
 * `crates/foundation` running the statutory staffing ratios against the district's own grade-band
 * enrollment, priced at the FY2027 statewide factor set.
 *
 * `published_aggregate` and `residual` travel with them on purpose. Claiming to reproduce a number
 * is worth nothing without showing the difference, and the difference here is about a dollar on
 * figures in the millions — twenty-two elements each rounded where the department rounds.
 */
const BaseCostBuildUpSchema = z
  .object({
    // A — teacher base cost, R.C. 3317.011(D).
    classroom_teachers: num,
    special_teachers: num,
    substitutes: num,
    professional_development: num,
    teachers: num,
    // B — student support, R.C. 3317.011(E).
    counselors: num,
    librarians: num,
    wellness: num,
    academic_cocurricular: num,
    safety: num,
    supplies: num,
    technology: num,
    student_support: num,
    // C — district leadership and accountability, R.C. 3317.011(F).
    superintendent: num,
    treasurer: num,
    other_administrators: num,
    fiscal_support: num,
    emis: num,
    leadership_support: num,
    itc: num,
    district_leadership: num,
    // D — building leadership and operation, R.C. 3317.011(G).
    building_leadership_staff: num,
    building_support: num,
    building_operation: num,
    building_leadership: num,
    // E — athletics, R.C. 3317.011(H).
    athletic_cocurricular: num,
    funded_classroom_teachers: num,
    funded_special_teachers: num,
    computed_aggregate: num,
    published_aggregate: num,
    residual: num,
  })
  .strict();

/**
 * One tax year of a district's property tax base and the charge on it, from Table SD-1.
 *
 * The Department of Taxation's table, not the Department of Education's — the local half of the
 * formula measured by the other half of the state. Where the two overlap they agree: SD-1's
 * effective Class I rate matches the District Profile Report's for all 606 districts carrying
 * both, to 0.01 mills.
 *
 * Two years are carried because the mechanism only exists as a change. H.B. 920's reduction
 * factors roll an effective rate back as valuation rises and cannot roll it below twenty mills,
 * so what a reappraisal does to a district depends on which side of that floor it is on — and one
 * year cannot show that.
 */
const PropertyTaxYearSchema = z
  .object({
    tax_year: z.number().int(),
    /** Class I: residential and agricultural, which carry their own reduction factor. */
    class1_value: num,
    /** Class II: commercial, industrial, mineral, railroad. */
    class2_value: num,
    /** Public utility tangible property — neither class, and not reduced. */
    public_utility_value: num,
    total_value: num,
    agricultural_value: num,
    residential_value: num,
    commercial_value: num,
    industrial_value: num,
    mineral_value: num,
    railroad_value: num,
    /** Effective Class I operating millage, after reduction factors. */
    class1_rate: num,
    class2_rate: num,
    class1_taxes_charged: num,
    class2_taxes_charged: num,
    /** Both classes, excluding joint vocational operating levies. */
    real_property_taxes_charged: num,
    public_utility_taxes_charged: num,
    value_per_pupil: num,
    /**
     * The pupil count Table SD-1 divides by, which is not the funding formula's.
     *
     * The two departments publish the same taxable valuation — multiply the profile report's
     * `assessed_valuation_per_pupil` by its enrolled ADM and `total_value` comes back to 1.000
     * for all 606 districts. The pupil counts differ: Columbus is 43,019 to the Department of
     * Education and 71,947 here, Youngstown 4,322 against 9,655. Taxation counts children
     * residing in the district; Education counts the ones it teaches, and the gap is charter,
     * voucher and open-enrolment-out students.
     */
    adm: num,
  })
  .strict();

/**
 * What the mechanism the Fair School Funding Plan replaced would charge this district today.
 *
 * `regime-diff` holds the plan's own base cost fixed and swaps the local share for the
 * charge-off: a flat statutory millage, uniform statewide, against assessed valuation. A
 * counterfactual at current inputs, not a reconstruction of any year the charge-off governed.
 *
 * It belongs beside the property tax because it *was* a property tax calculation, and because
 * its documented failure is a millage fact: the rate was uniform while H.B. 920 made effective
 * rates anything but, so a district whose own rate had fallen below it was charged for revenue
 * it could not collect.
 */
const RegimeCounterfactualSchema = z
  .object({
    /** The statutory rate the counterfactual runs at — the charge-off's terminal 23 mills. */
    charge_off_mills: num,
    /** Deemed local share per pupil: the rate against valuation. */
    charge_off_local_share: maybeNum,
    /** Local capacity per pupil as the plan measures it. `null` where the minimum share binds. */
    local_capacity: maybeNum,
    /** Base cost aid per pupil under the charge-off, floored at zero — it had no minimum. */
    aid_charge_off: maybeNum,
    /** Base cost aid per pupil as the plan computes it. */
    aid_fsfp: maybeNum,
    /** Plan minus charge-off. Positive means the district gained by the change. */
    difference: maybeNum,
    /** What the one aligned component fails to explain. Zero is the expected answer. */
    residual: maybeNum,
    /** Whether the charge-off would run past the whole base cost it is subtracted from. */
    exceeds_base_cost: z.boolean(),
    /** Effective Class I mills short of the rate it would be charged at. The phantom revenue. */
    mills_short_of_charge_off: maybeNum,
    /**
     * Share of taxable value the charge-off reaches, after the reappraisal phase-in.
     *
     * The charge-off applied to **recognized valuation**, not to total taxable value: a
     * revaluation's inflationary increase is phased in over three years. One where the phase-in
     * has finished, below one where it has not.
     */
    recognized_share: num,
    /** Tax year the district's county last reappraised or updated. */
    reappraisal_year: num,
    /** Per pupil the charge-off would be overstated by if run on total taxable value. */
    overstated_by: maybeNum,
  })
  .strict();

/**
 * H.B. 920 run against one district by the `millage` crate, rather than described.
 *
 * Every other property-tax figure in the feed is a published column copied across. These are
 * computed, which is why they can say three things no published column states: how much of the
 * voted rate the reduction factors have taken, what those factors alone predict for the current
 * tax year, and how far the charged rate departs from that prediction.
 *
 * The residual is the field worth reading. Reduction factors reach neither new construction nor
 * newly voted millage — the statute exempts both — so the gap between predicted and observed is
 * not error. It is the millage the factors do not touch, and its sign says which kind.
 */
const MillageAnalysisSchema = z
  .object({
    /** The tax year `observed_rate` and `predicted_rate` describe. */
    tax_year: z.number().int(),
    /** Effective Class I rate the prior year — the base the prediction runs from. */
    prior_rate: num,
    /** Effective Class I rate this year, as Table SD-1 publishes it. */
    observed_rate: num,
    /** What reduction factors alone predict, held at the statutory floor. */
    predicted_rate: num,
    /** `observed_rate - predicted_rate`, in mills. What the factors cannot account for. */
    residual: num,
    /** Whether the floor is what stopped the reduction. */
    at_floor: z.boolean(),
    /** Fraction of the voted rate H.B. 920 has taken. `null` without a profile row. */
    cumulative_reduction: maybeNum,
    /** What one mill raises per pupil — over SD-1's own ADM, matching `value_per_pupil`. */
    yield_per_mill_per_pupil: num,
  })
  .strict();

/**
 * Where a district's operating money went in FY2025, per pupil, by function.
 *
 * The report card's spending file — a different source and basis from the audited actuals in
 * `finances`, and a per-pupil figure rather than a total. The two answer different questions and
 * adding them would double-count, which is why they are separate blocks and separate cards.
 *
 * `classroom_instruction` and `nonclassroom` are the department's own roll-ups and partition
 * operating spending exactly; the named functions sit inside one or the other.
 */
const SpendingByFunctionSchema = z
  .object({
    /** Unweighted ADM — the headcount denominator, not the need-weighted one. */
    adm: num,
    operating_per_pupil: num,
    classroom_instruction: num,
    nonclassroom: num,
    instruction: num,
    pupil_support: num,
    instructional_staff_support: num,
    general_admin: num,
    school_admin: num,
    operations_maintenance: num,
    pupil_transportation: num,
    other_support: num,
    food_service: num,
  })
  .strict();

/** One district, as the feed carries it. */
const DistrictSchema = z
  .object({
    /** Six digits, always. 28 of the 609 *names* are shared, so this is the only safe key. */
    irn: z.string().regex(/^\d{6}$/, "an IRN is six digits"),
    name: z.string().min(1),
    /**
     * The county the department attributes the district to.
     *
     * One county per district — the department's own simplification, since school district
     * boundaries cross county lines freely and the calculator picks one anyway. Good enough to
     * group peers by, and not good enough to sum into a figure called the county's, which is why
     * `/county/…` compares districts rather than reporting county totals.
     */
    county: z.string().min(1),
    /**
     * The payments outside foundation funding: the performance supplement and the two enrolment
     * supplements.
     *
     * `[H] Foundation Funding` is base cost plus the six categoricals, and the guarantee holds a
     * district at it. These sit in `[R] Total State Support` instead, so nothing cushions a fall
     * in either — a district that drops a star, or slips below 3% growth, loses the money.
     */
    supplements: z
      .object({
        /** $13 a pupil times the greater of the two ratings, for districts clearing any of three routes. */
        performance: num,
        performance_eligible: z.boolean(),
        stars: maybeNum,
        progress: maybeNum,
        /** $40 a pupil, every district, no test. */
        base_funding: num,
        /** The three-year enrolment change the 3% test is applied to. */
        enrollment_change: num,
        growth_eligible: z.boolean(),
        /** $250 on every pupil — not the pupils gained — for a district that cleared 3%. */
        growth: num,
        /** What clearing it would have paid a district that did not. `null` where it did. */
        growth_forgone: maybeNum,
      })
      .strict(),
    /**
     * Where this district sits among America's, on federal definitions.
     *
     * Every other figure in this feed is Ohio describing itself, which cannot say whether Ohio is
     * unusual. This is 10,382 comparable school districts in every state on the Census Bureau's
     * own definitions.
     *
     * Three caveats. The year is **FY2022** against the model's FY2027. The denominator is the
     * **federal** fall membership, not Ohio's ADM — never show a per-pupil figure from here beside
     * one from the funding model without saying so. And the comparison set excludes charter
     * agencies and non-unified districts; `null` for the one Ohio K-8 district it leaves out.
     */
    national: z
      .object({
        local_share: num,
        local_share_percentile: num,
        revenue_per_pupil: num,
        revenue_per_pupil_percentile: num,
        spending_per_pupil: num,
        spending_per_pupil_percentile: num,
      })
      .strict()
      .nullable(),
    /**
     * The guarantee's machinery, and the second hold-harmless stacked on it.
     *
     * The guarantee is the FY2021 funding base less an **open-enrolment clawback** less foundation
     * funding — the clawback charges the full statewide average base cost per pupil for every FTE
     * lost beyond a threshold, and reaches 43 districts. Above it sits a second hold-harmless
     * against a larger FY2021 base that includes transportation, reaching 144 districts of which
     * 17 are not on the guarantee at all.
     */
    transition: z
      .object({
        funding_base: num,
        open_enrollment_prior: num,
        open_enrollment_current: num,
        open_enrollment_threshold: num,
        open_enrollment_adjustment: num,
        fy21_funding_base: num,
        transition_supplement: num,
      })
      .strict(),
    /**
     * Preschool special education: a flat $4,000 a pupil plus the six weights at half, prorated.
     *
     * The flat component is 69% of the program and is not reduced by the state share, so for most
     * of what this pays the wealthiest district and the poorest are funded identically. And the
     * proration no longer fits: the sheet carries a $147.5m appropriation limit beside the factor,
     * and at the stated factor the program totals $148.4m.
     */
    preschool_special_education: z
      .object({
        adm: z.tuple([num, num, num, num, num, num]),
        aid: z.tuple([num, num, num, num, num, num]),
        total: num,
        /** What the flat $4,000 component alone is worth. */
        flat_component: num,
        /** What the program would pay without the proration. */
        unprorated: num,
      })
      .strict(),
    /**
     * Transportation, the largest thing outside foundation funding.
     *
     * $726m, plus $183m of special education transportation — transportation alone is larger than
     * special education, making it the second-largest single program in Ohio's school funding.
     * Two competing rate bases with the district paid the greater, a 50% state minimum share
     * against the formula's 10%, two supplements rewarding opposite things, its own guarantee, and
     * a proration factor meaning the appropriation did not cover the special education line.
     */
    transportation: z
      .object({
        public_riders: num,
        /** Weighted double. */
        nonpublic_riders: num,
        /** Weighted one and a half. */
        community_riders: num,
        weighted_riders: num,
        /** The two competing bases. The district is paid the greater, and which one is invisible. */
        per_rider_base: num,
        per_mile_base: num,
        paid_on_miles: z.boolean(),
        /** The state share after the 50% floor, which binds for most of the state. */
        effective_state_share: num,
        school_bus: num,
        mass_transit: num,
        other: num,
        efficiency: num,
        density: num,
        efficiency_index: num,
        district_density: num,
        /** A second transitional guarantee, on a FY2021 base. */
        fy21_base: num,
        guarantee: num,
        total: num,
        special_education: num,
        /** What the special education line would have been without the proration. */
        special_education_unprorated: num,
      })
      .strict(),
    /**
     * The Ohio House districts this district lies in, largest share first.
     *
     * Usually one — 270 of 609 districts sit inside a single House district — and up to eleven,
     * which is Columbus. Derived from census blocks rather than published; see the feed's
     * top-level `house_districts` for what that supports.
     */
    house_districts: z.array(
      z.object({ number: z.string().min(1), share: num }).strict(),
    ),
    /** Base cost enrolled ADM: the greater of the three-year average and the current year. */
    adm: num,
    /** Current-year enrolled ADM, FY2026. The denominator the state share is paid on. */
    current_year_adm: num,
    base_cost_per_pupil: num,
    aggregate_base_cost: num,
    /** How that aggregate is assembled — the one thing here that is computed, not quoted. */
    base_cost_build_up: BaseCostBuildUpSchema,
    /** TY2023 and TY2024, oldest first. Empty where the district is absent from SD-1. */
    property_tax: z.array(PropertyTaxYearSchema),
    /** `null` for the two districts with no report-card spending row. */
    spending_by_function: SpendingByFunctionSchema.nullable(),
    /** The state's share of base cost alone, before every categorical. */
    base_cost_state_share: num,
    /** Targeted assistance, special education, DPIA, English learner, gifted, career-technical. */
    categorical_funding: num,
    /**
     * The part of `categorical_funding` priced in the statewide average base cost per pupil.
     *
     * Special education, English learners and career-technical — each `weight × $8,241.61 ×
     * count × state share`. A base cost lever moves these too, and `apply()` scales them. Sent
     * from the bundle rather than re-derived here so the Rust and TypeScript implementations
     * cannot disagree about which programs count.
     */
    base_cost_denominated_categoricals: num,
    /** DPIA alone — the phase-in dials it separately from everything else. */
    dpia_funding: num,
    /**
     * `[H2] − [H3]` — the general slice of the FY2020 funding base.
     *
     * The origin the general phase-in interpolates from. R.C. 3317.022 pays
     * `base + pct × (computed − base)`, so this is what a district receives at a 0% phase-in.
     */
    general_funding_base: num,
    /** `[H3]` — the DPIA slice, anchored to the district's FY2019 DPIA payment. */
    dpia_funding_base: num,
    fy21_funding_base: num,
    /**
     * How much of `[L1]` is the guarantee the *previous* formula paid.
     *
     * Not a column of the department's model: `[L1]` is published whole, and this is joined from
     * two further published files by `project::transition_base`. It is here because Section
     * 265.225's third reading subtracts it — `backstop: "rebased"` tops a district up to `[L1]`
     * less this, rather than to `[L1]` — and a mirror that has not been given a subtrahend cannot
     * compute the reading. Two checkpoints hold this page to it.
     *
     * Flat rather than inside `transition` for the reason `fy21_funding_base` is: the panel type
     * omits that block.
     */
    guarantee_in_fy21_base: num,
    /**
     * `[H2] − [I1]` floored at zero: the level the guarantee holds the district at.
     *
     * Published for every district, not only the guaranteed ones. Deriving it as
     * `on_guarantee ? realized : 0` gave the 315 formula districts no floor at all.
     */
    guarantee_floor: num,
    /**
     * `d1a` — FY2025 economically disadvantaged ADM, the count the DPIA blend weighs 65%.
     *
     * Flat here rather than reached through the `dpia` block, which the slim panel omits. The
     * blend is a lever, so the browser recomputes DPIA from its two counts instead of scaling
     * the published column.
     */
    dpia_econ_disadvantaged_adm: num,
    /** `d1b` — FY2026 directly certified ADM, the other 35%. */
    dpia_directly_certified_adm: num,
    /**
     * `[b]` — the FY2019 targeted assistance wealth index the repealed supplemental tier is
     * scaled on. Zero where the district has no FY2019 history, which is where the tier cannot
     * reach it either.
     */
    supplemental_wealth_index: num,
    /** `[H]` — whether the two FY2019 tests that tier gated on are met. */
    supplement_eligible: z.boolean(),
    /**
     * Transportation's five payment components before any state share is applied.
     *
     * The department publishes transportation **net**, so a different floor cannot be priced by
     * scaling the total. Recovered once in Rust — `components / max(own share, the floor in
     * force)` — rather than in the browser.
     */
    transportation_gross: num,
    /** `[F]` — the transportation guarantee, which no state share touches. */
    transportation_guarantee: num,
    /** `[b4]` — the district's own share, which the floor is a `max` against. */
    transportation_state_share: num,
    /**
     * `[G] Total` — what the district was actually paid, at the floor in force.
     *
     * The fallback where a share or components are missing, and at the floor in force it must
     * equal `gross × max(own share, floor) + guarantee` — which makes the recovery checkable
     * from the feed rather than trusted.
     */
    transportation_paid: num,
    /**
     * Special education's six weighted categories: ADM and the aid each produces.
     *
     * The weights span a factor of sixteen — 0.2435 for Category 1 against 3.9554 for Category 6
     * — and the money runs against them. Category 6 is 15% of pupils statewide and 48% of the
     * program; Category 2 is 65% of pupils and 34%.
     */
    special_education: z
      .object({
        adm: z.tuple([num, num, num, num, num, num]),
        aid: z.tuple([num, num, num, num, num, num]),
      })
      .strict(),
    /**
     * Career-technical's five categories, plus associated services at a sixth weight.
     *
     * Weighted against a **career-technical** base cost of $9,855.62 rather than the $8,241.61
     * every other weighted categorical uses, so a CTE weight and a special education weight are
     * not on the same scale.
     */
    career_technical: z
      .object({
        fte: z.tuple([num, num, num, num, num]),
        aid: z.tuple([num, num, num, num, num]),
        associated_services: num,
      })
      .strict(),
    /**
     * English learners' three categories, whose weights **descend** — 0.2104, 0.1577, 0.1053.
     *
     * Category 1 is the most recently arrived learner and is funded at twice Category 3, so the
     * program tapers as need persists. Every other weighted categorical runs the other way.
     */
    english_learners: z
      .object({
        adm: z.tuple([num, num, num]),
        aid: z.tuple([num, num, num]),
      })
      .strict(),
    /**
     * DPIA: a blend of two poverty counts, and an index that is **squared**.
     *
     * Aid scales with the square of relative poverty, so a district at twice the state's rate
     * scores four times the index rather than twice.
     */
    dpia: z
      .object({
        economically_disadvantaged_adm: num,
        directly_certified_adm: num,
        weighted_adm: num,
        percentage: num,
        index: num,
      })
      .strict(),
    /**
     * Targeted assistance: two tiers that measure different things and add.
     *
     * The capacity tier pays 0.8% of the shortfall below the median district's *total* weighted
     * wealth, phased by district size. The wealth tier is a rate against wealth per **resident**
     * pupil, paid on **enrolled** pupils — two counts, one line apart in the same formula.
     */
    targeted_assistance: z
      .object({
        property_valuation: num,
        federal_gross_income: num,
        weighted_wealth: num,
        capacity_index: num,
        capacity_amount: num,
        wealth_per_pupil: num,
        wealth_index: num,
        wealth_amount: num,
        resident_adm: num,
        supplement_eligible: z.boolean(),
      })
      .strict(),
    /**
     * R.C. 3317.017's per-pupil local capacity, term by term.
     *
     * 60% of the three-year valuation, 20% of gross income, and 20% of median income times
     * returns, each per base-cost pupil, with each weighted term **already multiplied by the
     * rate**. The page adds the three and never applies a weight itself, so the weights live in
     * `crates/local-capacity` alone. The terms must sum to `per_pupil`, and `per_pupil` must
     * match `regime.local_capacity`, the department's published figure; `capacity.ts` checks
     * both before the table is drawn. Nullable for a district missing an income input, which no
     * district in the FY2027 calculator is.
     */
    capacity: z
      .object({
        valuation_per_pupil: num,
        gross_income_per_pupil: num,
        median_income_per_pupil: num,
        median_income: num,
        tax_returns: num,
        income_ratio: num,
        capacity_rate: num,
        valuation_term_per_pupil: num,
        gross_income_term_per_pupil: num,
        median_income_term_per_pupil: num,
        per_pupil: num,
        /**
         * The same three measures in the year before's model, as that calculator publishes them
         * and unrated: dated by the `formula.prior` series, never by a key. Null where that model
         * carries no capacity for the district.
         */
        prior: z
          .object({
            valuation_per_pupil: num,
            gross_income_per_pupil: num,
            median_income_per_pupil: num,
            base_cost_enrolled_adm: num,
          })
          .strict()
          .nullable(),
      })
      .strict()
      .nullable(),
    /**
     * Gifted: two per-pupil amounts and three kinds of unit, with floors and a cap.
     *
     * A unit is a headcount entitlement priced like a salary. Coordinator units are floored at 0.5
     * and capped at 8; specialist units are floored at 0.3 in each band. So a district that
     * identifies no gifted pupils still draws $93,993 before its state share — gifted is the one
     * categorical with a floor rather than a proportion.
     */
    gifted: z
      .object({
        identification: num,
        referral: num,
        fte_k8: num,
        fte_9_12: num,
        coordinator_units: num,
        coordinator_aid: num,
        specialist_k8_units: num,
        specialist_k8_aid: num,
        specialist_9_12_units: num,
        specialist_9_12_aid: num,
        entirely_on_the_floor: z.boolean(),
      })
      .strict(),
    /**
     * `[a] Enrolled ADM` — the pupil count four of the six categoricals are paid on.
     *
     * Not `adm`, which averages three years, and not `current_year_adm`. It equals the latter in
     * 608 of 609 districts and differs in Akron by fifty pupils, so anything computed per pupil
     * from a categorical amount belongs over this one.
     */
    categorical_adm: num,
    /**
     * The same total, as its six parts.
     *
     * It was a residual for eight phases — core foundation funding less the state share of base
     * cost, exact and uninterrogable. The six behave nothing alike: targeted assistance is
     * equalisation and is zero for 135 districts; DPIA tracks poverty. A page showing the sum
     * cannot say which kind of money a district is getting.
     */
    categoricals: z
      .object({
        targeted_assistance: num,
        special_education: num,
        dpia: num,
        english_learners: num,
        gifted: num,
        career_technical: num,
      })
      .strict(),
    formula_aid_per_pupil: num,
    realized_aid_per_pupil: num,
    /**
     * The three observed years of the biennium, on two measures that disagree.
     *
     * `total_*` is the department's `[R] Total State Support`; `foundation_*` is core foundation
     * funding plus the guarantee, which is the narrow measure `crates/project` computes and the
     * only one it can project. Statewide over these years the two move in opposite directions —
     * total state support up $145.0M, foundation aid down $114.5M — so a figure drawn from here
     * has to say which it is. `web/src/lib/biennium.ts` is the only module that reads them.
     *
     * `year_*` are the three fiscal years as data, so no page writes one. `series_years`'
     * `biennium` row dates the card as a span; these date its three columns.
     *
     * `line_*` splits the change on the wide measure across the department's payment lines and is
     * exhaustive: the five sum to `total_terminal - total_baseline` to the cent.
     *
     * `observed` is the same three years' detail, by position — index 0 is `year_baseline`. Each
     * entry names the five supplements (parts of total state support, not of foundation aid), the
     * phase-in's base, calculated and paid figures (foundation aid before the guarantee), the
     * published state share, and transfers with net funding. A `null` is a figure that year's file
     * does not publish — FY2025 has no state share, FY2026 no transfers — and is never a zero.
     * The named supplements' change matches `line_supplements` to within cent rounding.
     *
     * Each entry also carries the three other payment lines as levels — `transportation`,
     * `special_education_transportation`, `preschool_special_education` — so foundation aid, those
     * three and the five supplements make up `total_*` in every year to within cent rounding. And
     * the year's `enrolled_adm`, null for FY2025, whose payment report carries no enrollment inputs.
     *
     * `dpia` is Disadvantaged Pupil Impact Aid as the year's formula computes it, null for FY2025.
     * It is a component of `phase_in_calculated`, not a payment line, so it is added to neither
     * measure: it reaches foundation aid through the phase-in, and not at all at the base.
     *
     * `valuation` is assessed valuation for the tax years in `valuation_tax_years`, oldest first.
     */
    biennium: z
      .object({
        observed: z
          .array(
            z
              .object({
                targeted_assistance: num,
                formula_transition: num,
                base_funding: num,
                enrollment_growth: num,
                performance: num,
                transportation: num,
                special_education_transportation: num,
                preschool_special_education: num,
                enrolled_adm: maybeNum,
                funding_base: num,
                phase_in_calculated: num,
                phase_in_paid: num,
                state_share: maybeNum,
                transfers: maybeNum,
                service_center_charge: maybeNum,
                other_adjustments: maybeNum,
                net_state_funding: maybeNum,
                dpia: maybeNum,
              })
              .strict(),
          )
          .length(3),
        valuation: z.array(num).length(3),
        valuation_tax_years: z.array(z.number().int()).length(3),
        year_baseline: num,
        year_middle: num,
        year_terminal: num,
        total_baseline: num,
        total_middle: num,
        total_terminal: num,
        foundation_baseline: num,
        foundation_middle: num,
        foundation_terminal: num,
        line_foundation: num,
        line_transportation: num,
        line_special_education_transportation: num,
        line_preschool_special_education: num,
        line_supplements: num,
      })
      .strict(),
    /**
     * What kind of district the department says this is — its 2013 similar-district grouping.
     *
     * Optional because the feed writes the key only where the department's roster carries the
     * IRN. For this panel that is all 609; the five rows the roster has and the panel does not
     * are districts closed or merged since 2013.
     *
     * # Two things this must not be read as
     *
     * **`code` is not a rank.** `0` is the department declining to classify — five districts
     * *removed from the analysis*, three of them here — and not the bottom of a scale. That is
     * why `locale` is absent exactly there, and never invented.
     *
     * **`code` is not a poverty band.** The scheme orders on urbanicity with poverty as the
     * secondary term inside each locale, so median student poverty runs 46.4% at code 1, 36.7%
     * at 2, 29.0% at 3 and back up to 51.5% at code 4. Anything that puts 1→8 on an ordered ramp
     * is asserting a monotone four of the eight steps break.
     *
     * # The label is current and its evidence is eleven years old
     *
     * The scheme was last revised in 2013 and amended in January 2015. It is the classification
     * in force — there is nothing newer — but a district labelled *High Student Poverty* was one
     * then. The measures it was classified on stay in `dispersion::typology` rather than being
     * fed, so nothing downstream can mistake a 2013 poverty share for a current one.
     */
    typology: z
      .object({
        code: num,
        label: z.string(),
        short: z.string(),
        locale: z.string().optional(),
      })
      .strict()
      .optional(),
    guarantee: num,
    on_guarantee: z.boolean(),
    /** At or below the statutory floor, so reduction factors have stopped operating. */
    at_millage_floor: z.boolean(),
    /** Above it by less than a twentieth of a mill, where the binary stops meaning anything. */
    near_millage_floor: z.boolean(),
    at_minimum_state_share: z.boolean(),
    valuation_per_pupil: maybeNum,
    effective_class1_millage: maybeNum,
    /** The rate voters approved, which is not the rate anyone pays. */
    voted_operating_millage: maybeNum,
    /** The calculator run against this district. `null` without two tax years. */
    millage: MillageAnalysisSchema.nullable(),
    /** What the replaced mechanism would charge. `null` without a valuation. */
    regime: RegimeCounterfactualSchema.nullable(),
    operating_expenditure_per_pupil: maybeNum,
    economically_disadvantaged: maybeNum,
    /** FY2024 to FY2026. FY2026 is partly departmental estimate. */
    enrollment_change: maybeNum,
    /**
     * Enrolled ADM for FY2024, FY2025, FY2026 — the years `projection.base_year` ends.
     *
     * A tuple of exactly three, not an array: a district without a full history cannot be
     * projected, and a page that quietly dropped it would report a statewide total over a subset
     * of the panel.
     */
    adm_history: z.tuple([num, num, num]),
    long_run_enrollment_rate: num.nullable(),
    /** Achievement, growth, and need. `null` for the three districts with no report card. */
    outcome: DistrictOutcomeSchema.nullable(),
    /**
     * Six closed fiscal years of **actuals**, oldest first. Empty where no filing was found.
     *
     * The only figures in this feed that are a record rather than a model. They come from the
     * district's own five-year forecast filing, not from the funding calculator, and the two are
     * differently constructed. Never render one as a check on the other.
     */
    finances: z.array(FinanceYearSchema),
    /**
     * The casino county student fund, oldest year first.
     *
     * Money the state hands this district that no other figure in the record counts — it is not an
     * appropriation to the department, so it is absent from `realized_aid_per_pupil`, from
     * `categoricals`, and from the `finances` rows, which carry only the general fund.
     */
    casino: z.array(CasinoYearSchema),
    /**
     * County funds the district was paid out of in the most recent distribution, or `null` where
     * it took nothing in it. A district is paid once per county it has resident students in, so
     * this is a fact about how far its catchment reaches — 1 for 178 of the 609 and up to 7.
     */
    casino_counties: z.number().int().positive().nullable(),
    /**
     * The district's row on the department's EdChoice designated building list, or `null` for one
     * the list does not carry.
     *
     * Eligibility, not participation: a designated building is one whose students *may* claim a
     * traditional EdChoice scholarship. Nothing published says which district a scholarship was
     * charged against, so a page must not present this count as uptake.
     *
     * `null` and `{ listed: n, designated: 0 }` are different facts and the distinction is why
     * this is nullable — three districts are absent from the file; 528 are on it with nothing
     * designated.
     */
    designated: DesignatedSchema.nullable(),
    /**
     * The chartered nonpublic schools whose address lies in the district, at the October the
     * `nonpublic_schools` series year names, in IRN order. Empty for none.
     *
     * Counts only. Auxiliary services is paid through this district, but no source this project
     * reads says what the district received, so a page must not multiply these by a rate.
     */
    nonpublic_schools: z.array(NonpublicSchoolSchema),
  })
  .strict();

/**
 * One state's school finance, from the Census Bureau's Annual Survey of School System Finances.
 *
 * Money is in **thousands of dollars**, as the survey reports it. Enrolment is a headcount.
 */
const StateFinanceSchema = z
  .object({
    fips: z.string().regex(/^\d{2}$/),
    name: z.string(),
    systems: z.number().int().positive(),
    enrollment: num,
    total_revenue: num,
    federal_revenue: num,
    state_revenue: num,
    local_revenue: num,
    /** Zero for the twelve states whose districts are funded by a parent government. */
    property_tax_revenue: num,
    parent_government_revenue: num,
    current_spending: num,
  })
  .strict();

/**
 * Where Ohio sits among the states — the only federal source in this feed.
 *
 * Every other figure here is Ohio describing itself, which means the corpus could restate the
 * *DeRolph* claim about over-reliance on local property tax and never test it. "Too heavily"
 * needs something to compare against.
 */
const NationalSchema = z
  .object({
    fiscal_year: z.number().int(),
    states: z.array(StateFinanceSchema).length(51),
    ohio_local_rank: z.number().int().positive(),
    ohio_state_rank: z.number().int().positive(),
    ohio_spending_rank: z.number().int().positive(),
    /** Over `independent_states`, not over all 51 — see `StateFinanceSchema.property_tax_revenue`. */
    ohio_property_tax_rank: z.number().int().positive(),
    independent_states: z.number().int().positive(),
    national_local_share: num,
    national_state_share: num,
    national_spending_per_pupil: num,
  })
  .strict();

/** Statewide aggregates, so a district can be positioned without recomputing. */
const StatewideSchema = z
  .object({
    districts: z.number().int().positive(),
    on_guarantee: z.number().int().nonnegative(),
    at_millage_floor: z.number().int().nonnegative(),
    near_millage_floor: z.number().int().nonnegative(),
    /** The rate voters approved, statewide median. */
    median_voted_millage: num,
    /** The rate anyone pays, statewide median. The gap between the two is H.B. 920. */
    median_effective_millage: num,
    /** Median of the per-district ratio — deliberately not one minus the ratio of the medians. */
    median_millage_reduction: num,
    /** What one mill raises per pupil: the median and the two ends of the range. */
    median_yield_per_mill: num,
    min_yield_per_mill: num,
    max_yield_per_mill: num,
    /** Median taxable value per pupil on Table SD-1's denominator, not the profile report's. */
    median_sd1_value_per_pupil: num,
    /** Districts whose effective rate is below the rate the charge-off would deem them able. */
    below_charge_off_rate: z.number().int().nonnegative(),
    /** Districts the charge-off would leave with no base cost aid at all. */
    charge_off_exceeds_base_cost: z.number().int().nonnegative(),
    /** Median change in base cost aid per pupil, charge-off to plan. */
    median_regime_difference: num,
    /** Districts receiving nothing from targeted assistance — it is equalisation and switches off. */
    districts_without_targeted_assistance: z.number().int().nonnegative(),
    at_minimum_state_share: z.number().int().nonnegative(),
    /**
     * The statewide economically disadvantaged percentage the DPIA index divides by.
     *
     * Not a constant: R.C. 3317.02(I)(1)(a)(i) defines it as a computation over the counts, so
     * the blend lever moves it. The browser rescales it the same closed-form way the Rust does.
     */
    dpia_statewide_percentage: num,
    /**
     * The highest FY2019 targeted assistance wealth index, which tops the supplemental scale.
     *
     * A rank rather than a value — Youngstown City's — so it cannot be computed from one
     * district and the browser has to be told it.
     */
    supplemental_top_index: num,
    /** The transportation minimum state share in force, 50% in FY2027. */
    transportation_floor: num,
    median_valuation_per_pupil: num,
    median_operating_expenditure_per_pupil: num,
    wealth_neutrality_formula: num,
    wealth_neutrality_realized: num,
    guarantee_total: num,
    realized_aid_total: num,
    minimum_state_share: num,
    /**
     * The two statewide medians targeted assistance's indices divide by.
     *
     * From `project::panel::categoricals`, carried here because the district page states them.
     * They were typed into that page until #107: a constant written into prose is always present,
     * always finite, and always exactly as stale as the last person to remember it — which is the
     * one failure `format.ts`'s em dash cannot surface.
     */
    targeted_assistance_median_weighted_wealth: num,
    targeted_assistance_median_wealth_per_pupil: num,
    /** The statewide median federal income R.C. 3317.017 divides each district's median by. */
    capacity_statewide_median_income: num,
    /** The income ratio at which the capacity rate reaches its 2.5% ceiling. */
    capacity_benchmark_ratio: num,
    /** The limit the preschool special education sheet prints beside its factor. */
    preschool_appropriation: num,
    /** That factor, carried to the eight places the sheet publishes it to. */
    preschool_proration: num,
    /** What the program pays at that factor, summed over the districts in this feed. */
    preschool_total: num,
    /** How the funding side relates to the outcome side. `null` if no district joined. */
    outcomes: OutcomeStatewideSchema.nullable(),
    /**
     * Closed fiscal years of actuals, summed over the districts in this feed.
     *
     * Summed in Rust so the page and the feed cannot disagree about which districts are in the
     * total. The panel behind it covers 660 reporting bodies including joint vocational
     * districts; this is the 609 the feed carries.
     */
    finances: z.array(FinanceYearSchema),
  })
  .strict();

/**
 * A price index, so any year of the panel can be restated in another year's dollars.
 *
 * The choice of index is a claim, so the label travels with the numbers: CPI-U is a general
 * consumer index and school costs are majority compensation, for which the Employment Cost Index
 * would be better and has shorter coverage. Any real-dollar figure must name it.
 */
/**
 * One of Ohio's 99 House districts, with school funding apportioned across it.
 *
 * # These are estimates and nothing publishes them
 *
 * The department computes funding per school district and stops. No House district is a unit of
 * account anywhere in Ohio's funding system, and 339 of 609 school districts straddle two or more
 * of them — so a House district figure has to be derived, by splitting each school district across
 * the House districts it overlaps in proportion to under-18 population from the 2020 census.
 *
 * The one guarantee is that the split is exact in aggregate: every school district's shares sum to
 * one, so the apportionment loses no dollar. The *serialized* seat totals are rounded before they
 * are written, so summing the House seats lands $2.06 above `statewide.realized_aid_total`, the
 * Senate seats $1.10 above it, and the two chambers differ from each other by $0.96. Do not reconcile them to the cent. Everything else is
 * an estimate, and any page showing one says so.
 */
const HouseDistrictSchema = z
  .object({
    number: z.string().min(1),
    adm: num,
    realized_aid: num,
    base_cost_state_share: num,
    categorical_funding: num,
    guarantee: num,
    districts_on_guarantee: z.number().int().nonnegative(),
    districts_at_minimum_state_share: z.number().int().nonnegative(),
    districts_wholly_inside: z.number().int().nonnegative(),
    members: z.array(
      z
        .object({
          irn: z.string().min(1),
          name: z.string().min(1),
          /** How much of the *school district* is here. */
          share: num,
          /** How much of *this House district's* pupils that school district provides. */
          share_of_house_district: num,
          adm: num,
          realized_aid: num,
          wholly_inside: z.boolean(),
        })
        .strict(),
    ),
  })
  .strict();

const DeflatorSchema = z
  .object({
    label: z.string().min(1),
    points: z.array(z.object({ fiscal_year: z.number().int(), index: num }).strict()),
    /**
     * Fiscal years the feed carries and this index cannot reach, oldest first.
     *
     * Named rather than left out. The index is CPI-U June and the appropriations series runs
     * FY1998-FY2027, so three years have no index — and a consumer seeing only the points cannot
     * tell a year the feed does not carry from one it carries and cannot deflate. Anything
     * offering a real-terms view of a year in here has to say it cannot, rather than quietly
     * showing nominal.
     */
    uncovered: z.array(z.number().int()),
  })
  .strict();

/** A policy in the shape the feed serializes it. */
const PolicyShapeSchema = z
  .object({
    guarantee: z.enum(["as-enacted", "removed", "rebase", "phase-out"]),
    guarantee_argument: num,
    base_cost_scale: num,
    minimum_state_share: num,
    phase_in_general: num,
    phase_in_dpia: num,
    /** Weight on directly certified ADM in the DPIA count. Current law is 0.35. */
    dpia_directly_certified_weight: num,
    /** Per-pupil rate at the top of the supplemental scale. Current law is zero. */
    supplemental_top_rate: num,
    /** Minimum state share applied to transportation. Current law is 0.5. */
    transportation_floor: num,
    /**
     * What happens to the formula transition supplement: all three readings of Section 265.225.
     *
     * `rebased` keeps the section and recomputes `[L1]` without the guarantee inside it, which is
     * what `guarantee_in_fy21_base` is carried for. It was absent here while the crate priced it,
     * so the page's own control offered two of the three columns the corpus reported — #490.
     */
    backstop: z.enum(["as-enacted", "repealed", "rebased"]),
  })
  .strict();

/**
 * A Rust-computed result this page must reproduce before it may compute its own.
 *
 * See `verify.ts`. The scenario builder re-derives the funding formula in TypeScript so a slider
 * does not need a round trip; these are what stop that second implementation from drifting away
 * from the first one unnoticed.
 */
const CheckpointSchema = z
  .object({
    label: z.string().min(1),
    policy: PolicyShapeSchema,
    /**
     * Change in **total state support** — realized aid and transportation together.
     *
     * Not realized aid alone. The transportation floor is a lever and moves a channel core
     * foundation funding does not contain, so a checkpoint on realized aid would agree with a
     * browser that had never implemented it.
     */
    cost: num,
    realized_aid: num,
    /** Total transportation aid under the policy, which is outside `realized_aid`. */
    transportation: num,
    gainers: z.number().int().nonnegative(),
    losers: z.number().int().nonnegative(),
    unmoved: z.number().int().nonnegative(),
    on_guarantee: z.number().int().nonnegative(),
    /**
     * What the policy did to the guarantee population, which `unmoved` does not say.
     *
     * A formula district can be unmoved because the lever pulled does not touch it; a guarantee
     * district is unmoved because nothing pulled can touch it until the formula overtakes its
     * frozen baseline. These three separate the two cases, and the page must reproduce them —
     * which means reproducing both runs rather than only the perturbed one.
     */
    held_throughout: z.number().int().nonnegative(),
    lifted_off: z.number().int().nonnegative(),
    pushed_on: z.number().int().nonnegative(),
    /**
     * The rest of what `/scenario`'s "What moved underneath" card renders.
     *
     * Three of that card's five rows were computed in the browser and compared against nothing —
     * directly beneath the claim that the page refuses to render until it has reproduced every
     * checkpoint. `crates/project`'s `Totals` had carried all three since it was written; the
     * checkpoint dropped them on the way out, so the gap was in the export rather than in the
     * computation.
     *
     * `at_minimum_state_share` is the one worth naming: it can rise but never fall, because
     * `censored` is read from the published model and never re-evaluated. Checking it against the
     * Rust does not make it say more than it can — see the caveat the card now carries — but it does
     * make the two implementations agree about what it says.
     */
    at_minimum_state_share: z.number().int().nonnegative(),
    guarantee: num,
    formula_aid: num,
  })
  .strict();

/**
 * One clause of a draft bill.
 *
 * `lever` is one of the five keys the scenario page's query string uses, or empty — and empty is
 * the case this schema exists to keep visible. A provision no lever reaches is exported with the
 * rest rather than filtered out of the feed, so a page rendering a draft cannot show its cost
 * without also holding what the cost leaves out.
 */
export const DraftProvisionSchema = z
  .object({
    ordinal: z.number().int().positive(),
    title: z.string().min(1),
    /** The Revised Code section it would amend, or `uncodified`. */
    authority: z.string().min(1),
    /** The corpus `parameter` node it binds. Empty where none exists. */
    parameter: z.string(),
    /** One of the five lever keys, or empty when nothing here can run it. */
    /*
     * The lever vocabulary, which is `project::drafts::Lever::key` and has to stay it.
     *
     * This read `phase-in-cat` where the Rust has always emitted `phase-in-dpia`, and nothing
     * caught it for as long as no draft bound that lever — a second hand-written copy of a closed
     * vocabulary, disagreeing quietly, which is the failure the Rust's own `key()` doc warns
     * about. It surfaced when `transport-floor` arrived and the feed stopped parsing.
     */
    lever: z.enum([
      "guarantee",
      "base-cost",
      "min-share",
      "phase-in",
      "phase-in-dpia",
      "dpia-blend",
      "supplemental",
      "transport-floor",
      "backstop",
      "",
    ]),
    /** The lever's value, in the string form the query string carries. */
    proposed: z.string(),
    /**
     * Why it does not price, or what the run is sized against where it does.
     *
     * Required non-empty on an unpriced provision by `crates/project`'s own test, because "not
     * runnable" alone is a shrug — the difference between a question somebody can work and one
     * nobody has scoped lives entirely in this string.
     */
    note: z.string().min(1),
  })
  .strict()
  /*
   * A provision that binds a lever has to carry a value that lever can take.
   *
   * `proposed` is a string because the guarantee's form is `rule:argument`, and the four numeric
   * levers were parsed with a bare `Number()`. `Number("1.04x")` is `NaN`, and a `NaN` reaching
   * `baseCostScale` turns every figure on the scenario page into `$NaN` across 609 districts —
   * under a banner saying these are the bill's numbers.
   *
   * Nothing in the committed feed does this; `crates/project` prices these. But the schema is the
   * boundary between a Rust guarantee and a JSON file, and this is the boundary's job.
   *
   * The blank is checked separately because `Number("")` is `0`, not `NaN` — so a finiteness test
   * alone admits an empty `proposed` as a base cost scale of zero, which is a scenario rather than
   * an error and would have rendered as one.
   */
  .refine(
    (p) =>
      p.lever === "" ||
      p.lever === "guarantee" ||
      // `backstop` is a word too, and one of three: Section 265.225 stands, is repealed, or is
      // recomputed without the guarantee inside `[L1]`. None of the three is a quantity, so a
      // finiteness test on `proposed` would reject all of them. See `PolicyShapeSchema.backstop`.
      p.lever === "backstop" ||
      (p.proposed.trim() !== "" && Number.isFinite(Number(p.proposed))),
    { message: "a numeric lever's `proposed` must parse as a finite number", path: ["proposed"] },
  )
  .refine(
    (p) =>
      p.lever !== "guarantee" ||
      ["as-enacted", "removed", "rebase", "phase-out"].includes(p.proposed.split(":")[0] ?? ""),
    { message: "a guarantee provision must name one of the four rules", path: ["proposed"] },
  );

/** A bill that is not law, with every provision it states. */
const DraftSchema = z
  .object({
    slug: z.string().min(1),
    provisions: z.array(DraftProvisionSchema).min(1),
  })
  .strict();

/**
 * A Rust-computed forecast this page must reproduce before it may draw a band.
 *
 * The same discipline as {@link CheckpointSchema}, applied to the harder half. Reproducing a
 * simulation checks one function; reproducing a forecast checks the projection, the prior, how the
 * interval compounds with the horizon, and the decision to re-run the formula at each end of the
 * enrollment band rather than scale the middle.
 */
const ForecastCheckpointSchema = z
  .object({
    label: z.string().min(1),
    policy: PolicyShapeSchema,
    fiscal_year: z.number().int(),
    realized_aid: num,
    low: num,
    high: num,
    adm: num,
    on_guarantee: z.number().int().nonnegative(),
  })
  .strict();

/**
 * What the projection has actually been wrong by at one horizon.
 *
 * Two figures and not one: the feed publishes a statewide total and six hundred district figures
 * from the same projections, and they do not carry the same bias. A correction that serves the
 * mean district is wrong for the total, which is why both are published and neither is applied.
 *
 * The pre-closure pair is `null` at the horizons no origin reaches without crossing the pandemic
 * shutdown — an absence, not a zero, and not the crossing figure wearing the other label.
 *
 * Positive means the projection ran high. These are log errors: a percentage is `exp(bias) - 1`.
 */
const ProjectionBiasSchema = z
  .object({
    horizon: z.number().int().positive(),
    mean_district: num,
    total: num,
    mean_district_pre_closure: num.nullable(),
    total_pre_closure: num.nullable(),
  })
  .strict();

/** How this feed's forecasts were made, and what their interval rests on. */
const ProjectionMetaSchema = z
  .object({
    /** The last observed fiscal year. Everything past it is forecast. */
    base_year: z.number().int(),
    /** The furthest year the checkpoints reach, and the furthest this page should offer. */
    horizon: z.number().int(),
    method: z.enum(["last-observed", "cagr", "damped", "shrunk", "linear"]),
    damping: num,
    shrink_weight: num,
    /**
     * Standard deviation of annual enrolled-ADM growth **across districts** — not within one.
     * Three observations cannot give a district's own variability.
     */
    sigma: num,
    z: num,
    prior_source: z.string().min(1),
    /**
     * The last fiscal year the plan's own sections apply to.
     *
     * Not a bound on the forecast — `horizon` is that. This is the year past which "current law"
     * stops naming a law, and a surface drawing a year beyond it has to say so.
     */
    statute_ends: num,
    /** Ordered by horizon, one to the deepest the Census panel scores. Empty if it is absent. */
    bias: z.array(ProjectionBiasSchema),
    checkpoints: z.array(ForecastCheckpointSchema),
  })
  .strict();

/**
 * One year of the Census Bureau's survey of Ohio school systems.
 *
 * The only part of the feed that reaches before FY2020, and the only part not measured by the
 * department's own formula. Roughly 950 agencies a year rather than 609 districts, on the
 * Bureau's enrollment count rather than ADM, and every figure here computed over the subset the
 * survey marks comparable. It does not reconcile with the FY2027 model and is not meant to.
 */
const HistoryYearSchema = z
  .object({
    fiscal_year: z.number().int(),
    districts: z.number().int().positive(),
    /** Shares of total revenue. They sum to 1 up to rounding. */
    local_share: num,
    state_share: num,
    federal_share: num,
    /** Mean local revenue per pupil, poorest and richest quartile of districts. */
    poorest_local_per_pupil: num,
    richest_local_per_pupil: num,
    /** The gap between them, and how much of it each level of government closes. */
    gap_per_pupil: num,
    state_closes_per_pupil: num,
    federal_closes_per_pupil: num,
  })
  .strict();

/**
 * One October of the free and reduced-price lunch report, MR-81.
 *
 * The third population and the third enrollment count in this feed, and the only series whose
 * denominator changes inside itself — `adm` through FY2010, `ce` from FY2011. `basis` is required
 * on every row rather than inferred from the year, because a consumer that has to know the
 * cutover to read a row is a consumer that will get it wrong once.
 *
 * A share, not a count and not a dollar. Nothing here may be compared to the formula side, which
 * counts 609 traditional districts on ADM; `sponsors` here includes community schools and county
 * boards of developmental disabilities.
 *
 * # Why `share` is nullable
 *
 * From FY2013 the department publishes MR-81 as three files, and only one of them still counts
 * applications. Community-eligibility sponsors collect none at all — every child eats free — so
 * their approval columns are zero by construction, and adding the three streams gives a share that
 * falls thirteen points in three years for a reason that is not poverty. Those Octobers carry
 * `floor` and `ceiling` and no share. `streams` says which kind of year a row is, and it is the
 * field to branch on rather than the year.
 */
const MealProgramYearSchema = z
  .object({
    /** The fiscal year the October falls in: October 1998 is FY1999. Contract 52.0.0 (#705). */
    fiscal_year: z.number().int(),
    /** Public sponsors the year is computed over, after excluding published corruption. */
    sponsors: z.number().int().positive(),
    /**
     * The denominator, summed over those sponsors.
     *
     * Present so the share can be checked and so `denominators.ts` can see this block at all —
     * its guard walks field names, and `share` is not one it recognises.
     */
    enrollment: num,
    /** Approvals, summed over those sponsors. Short by the community stream from FY2013. */
    approved: num,
    /**
     * Directly certified children under community eligibility, and zero before FY2013.
     *
     * Not an approval. Direct certification reaches families already on SNAP, TANF, foster care or
     * a homeless roll; an application reaches anyone under the income line who files one.
     */
    identified: num,
    /** `approved` over `enrollment`, and `null` for the Octobers published as three files. */
    share: num.nullable(),
    /** The lowest share the source supports: approvals plus directly certified children. */
    floor: num,
    /** The highest: what every sponsor may claim for, capped at enrollment school by school. */
    ceiling: num,
    /**
     * The share of the October's enrollment under sponsors that collect no applications.
     *
     * Zero through FY2012 and a sixth by FY2015. The size of the hole in `approved`, and it grows
     * because community eligibility is open to schools whose poverty is already high.
     */
    without_applications: num,
    /**
     * How many filings the October carries. One through FY2012, three from FY2013 — and **two**
     * in October 2021, when not one Provision 2 sponsor filed at all.
     */
    streams: z.number().int().positive(),
    /**
     * Whether this October is a reading of the state at all.
     *
     * False for exactly two. Under USDA's nationwide free-meal waivers a sponsor could serve
     * every student free without collecting one application, and almost every one stopped:
     * October 2020 and October 2021 carry 296 and 261 sponsors against about 850, and a quarter
     * of the enrolment. Their floor reads twenty points above the years either side and every
     * point of that is about who filed. `mealProgram.ts` breaks its series on this.
     */
    comparable: z.boolean(),
    /** Which denominator that is. Not inferred from the year — see above. */
    basis: z.enum(["adm", "ce"]),
  })
  .strict();

/**
 * One fiscal year of what the General Assembly appropriated to the department.
 *
 * An **input** to the funding system, where every other block here is an output of it. It is what
 * was set aside, not what any district received: an appropriation is a ceiling, and the formula's
 * proration factor exists because at least one line has been a residual claimant. Differencing
 * this against a payment produces a number that means nothing.
 *
 * `source` names which publication answers for the year — `workbook` for the greenbooks and
 * budget workbooks, `catalog` for the four years only the Catalog of Budget Line Items reaches
 * (FY2006-07 and FY2012-13). Where both speak they agree to the cent, so this is not a confidence
 * signal; it is so a reader can see that four years rest on a different document.
 */
const AppropriationYearSchema = z
  .object({
    fiscal_year: z.number().int(),
    /** Everything the department was appropriated, excluding the property tax reimbursements. */
    enacted: num,
    /** The formula's own lines: GRF 200550 (200501 before FY2006) and Lottery 200612. */
    foundation_funding: num,
    /** How many line items the total is over. */
    items: z.number().int().positive(),
    source: z.enum(["workbook", "catalog", "act"]),
  })
  .strict();

/**
 * One appropriation line the department is funded through, and the act that created it.
 *
 * `general_assembly` is `null` for roughly half the lines, because the Catalog's legal basis cites
 * only their current authority. Carried as unknown rather than filled from an earlier edition with
 * the same number: a line item number is reused, so inheriting an origin down a number would
 * attribute one programme's founding act to another's.
 *
 * `discontinued` is the publisher's own label and does **not** distinguish abolition from
 * consolidation — a line folded into another is discontinued too.
 */
const AppropriationLineSchema = z
  .object({
    fund: z.string().min(1),
    ali: z.string().min(1),
    name: z.string().min(1),
    /** The act as the Catalog writes it, or empty when it names none. */
    established_by: z.string(),
    general_assembly: z.number().int().nullable(),
    /** The year that General Assembly convened. `null` alongside `general_assembly`. */
    convened: z.number().int().nullable(),
    discontinued: z.boolean(),
  })
  .strict();

/** The whole feed. */
/**
 * What year one block of the feed is measured in.
 *
 * Ohio reckons three ways and they do not line up: a tax year is a calendar year whose revenue
 * reaches the district in the *following* fiscal year, a school year straddles two calendar years
 * and is published as `2024-25`, and a fiscal year runs July to June and is named for the June.
 * Every one of those is "2024" to somebody.
 *
 * `label` is a string and not a number because a school year has no single number, and `kind` is
 * carried separately so a consumer never has to infer the reckoning from the shape of the label.
 */
const SeriesYearSchema = z
  .object({
    series: z.string().min(1),
    kind: z.enum(["fiscal", "tax", "school"]),
    label: z.string().min(1),
    source: z.string().min(1),
  })
  .strict();

/**
 * One scholarship programme inside a funding unit.
 *
 * The unit is the statute's object and the programme is the report's, and they are not the same
 * partition: R.C. 3317.022(A)(10)'s educational choice unit pays both the traditional EdChoice
 * scholarship and the expansion. Six units, five programmes.
 */
const FundingUnitProgrammeSchema = z
  .object({
    slug: z.string().min(1),
    name: z.string().min(1),
    /** The corpus node documenting it. Renders at `/wiki/program/<node>`. */
    node: z.string().min(1),
    students: z.number(),
    expenditure: z.number(),
    /**
     * Whether the expenditure was derived by this project rather than published.
     *
     * True for exactly one of the five: the report gives Jon Peterson's spending as six
     * disability-category figures in a chart and never totals them.
     */
    derived: z.boolean(),
  })
  .strict();

/** One of the six funding units of R.C. 3317.022. */
const FundingUnitSchema = z
  .object({
    slug: z.string().min(1),
    name: z.string().min(1),
    authority: z.string().min(1),
    /**
     * The {@link SeriesYearSchema} key carrying this unit's year, reckoning and source.
     *
     * Never a year label. Three keys cover six units, because the four scholarship units are one
     * report.
     *
     * The three are enumerated rather than left as a string so that the key survives into
     * `year.ts`'s `SeriesKey` without a cast: the card that renders these rows dates every amount
     * from its own key, and a Rust-side rename that this schema accepted as "some string" would
     * reach the page as an undated figure rather than as a build failure.
     */
    series: z.enum([
      "funding_units.district",
      "funding_units.community",
      "funding_units.scholarship",
    ]),
    /** `model` where the figure projects a year not yet run, `report` where it accounts for one
     * that has. The units cannot be summed across this. */
    basis: z.enum(["model", "report"]),
    amount: z.number(),
    /** How much of `amount` this project derived rather than quoted. Zero for five of the six. */
    derived: z.number(),
    students: z.number().nullable(),
    /**
     * Districts or schools. `null` for the four scholarship units, and `null` rather than zero:
     * nothing published says which district a scholarship was charged against.
     */
    recipients: z.number().int().nullable(),
    /** What `recipients` counts, or empty where it is `null`. */
    recipients_noun: z.string(),
    programmes: z.array(FundingUnitProgrammeSchema),
  })
  .strict();

/** One Category 3 appropriation line. */
const NonpublicSupportLineSchema = z
  .object({
    ali: z.string().min(1),
    name: z.string().min(1),
    authority: z.string().min(1),
    amount: z.number(),
    /** Two nodes for three lines: `200659` is a reflux of `200511`'s own unspent money. */
    node: z.string().min(1),
  })
  .strict();

/**
 * One federal channel to nonpublic school pupils, beside Category 3 and never inside it.
 *
 * Each is at its own year under its own series: EANS last spent in FY2026 and the IDEA allocation
 * panel stops at FY2024, so neither shares Category 3's year or each other's.
 */
const NonpublicFederalSchema = z
  .object({
    slug: z.enum(["eans", "idea-proportionate-share"]),
    name: z.string().min(1),
    authority: z.string().min(1),
    series: z.enum(["funding_units.nonpublic_federal.eans", "funding_units.nonpublic_federal.idea"]),
    fiscal_year: z.number().int(),
    /** `actual` where it was spent; `allocation` where it is what an agency had to set aside. */
    kind: z.enum(["actual", "allocation"]),
    amount: z.number(),
    /** The channel's last year is before Category 3's: the grant has closed. */
    ended: z.boolean(),
    class: z.enum(["program", "revenue-stream"]),
    node: z.string().min(1),
  })
  .strict();

/**
 * One October of the nonpublic sector: a published count, or the interval masked cells leave.
 *
 * `exact` is true exactly when `floor === ceiling` and `censored === 0`. A chart must not draw a
 * line through a year that is not exact.
 */
const NonpublicOctoberSchema = z
  .object({
    fiscal_year: z.number().int(),
    floor: z.number().nonnegative(),
    ceiling: z.number().nonnegative(),
    censored: z.number().int().nonnegative(),
    exact: z.boolean(),
  })
  .strict();

/** Auxiliary services per pupil for one fiscal year, nominal: the quotient, or its interval. */
const NonpublicRateSchema = z
  .object({
    fiscal_year: z.number().int(),
    low: z.number().nonnegative(),
    high: z.number().nonnegative(),
    exact: z.boolean(),
  })
  .strict();

/**
 * How many of the latest October's schools the district pages list. Nested: `listed` is within
 * `placed`, which is within `schools`.
 */
const NonpublicPlacementSchema = z
  .object({
    series: z.literal("nonpublic_schools"),
    fiscal_year: z.number().int(),
    schools: z.number().int().nonnegative(),
    placed: z.number().int().nonnegative(),
    listed: z.number().int().nonnegative(),
  })
  .strict();

/**
 * Category 3 nonpublic school support, which is **not** one of the six funding units.
 *
 * It moves under R.C. 3317.024, 3317.06, 3317.062, 3317.063 and 3317.064, and a reader asking
 * what the state spends on nonpublic education is asking about it as well as about the
 * scholarships.
 */
const NonpublicSupportSchema = z
  .object({
    /** Its one {@link SeriesYearSchema} key, enumerated for the reason {@link FundingUnitSchema}'s is. */
    series: z.literal("funding_units.nonpublic_support"),
    fiscal_year: z.number().int(),
    /**
     * Whether `fiscal_year`'s amounts are an `appropriation`, an `adjusted` appropriation or an
     * `actual`. The last year or two of the ledger this is read from are appropriations, enacted
     * or adjusted, so a consumer should expect either and must not present it as money spent.
     */
    kind: z.string().min(1),
    total: z.number(),
    lines: z.array(NonpublicSupportLineSchema),
    /**
     * Federal money that reaches the same pupils. A separate layer: `total` is the three lines
     * above and must never have these added to it.
     */
    federal: z.array(NonpublicFederalSchema),
    /** The whole sector's K-12 count since October 1977. */
    octobers: z.array(NonpublicOctoberSchema).min(1),
    octobers_series: z.literal("funding_units.nonpublic_octobers"),
    /** Auxiliary services per pupil, nominal. */
    rates: z.array(NonpublicRateSchema).min(1),
    rates_series: z.literal("funding_units.nonpublic_rate"),
    placement: NonpublicPlacementSchema,
  })
  .strict();

/**
 * The six funding units of R.C. 3317.022, of which the rest of this feed is the first.
 *
 * The other five are not deductions from the district unit — the statute contains no such
 * deduction — they are computed beside it and paid directly. Nothing here may be summed across:
 * the district and community units model FY2027 and the four scholarship units account for the
 * 2024-25 school year, which is why every unit names its own `series`.
 */
const FundingUnitsSchema = z
  .object({
    authority: z.string().min(1),
    units: z.array(FundingUnitSchema).min(1),
    nonpublic_support: NonpublicSupportSchema,
  })
  .strict();

export const BundleSchema = z
  .object({
    contract_version: z.string().min(1),
    provenance: z.string().min(1),
    /**
     * The year the *formula* computes, and the year of nothing else on a district page.
     *
     * See {@link SeriesYearSchema}: a district page shows this beside a 2024 tax year, a 2024-25
     * report card, an FY2022 Census survey and a forecast reaching back to FY2020.
     */
    fiscal_year: z.number().int(),
    /** What year every other block is measured in, by series key. Sorted by key. */
    series_years: z.array(SeriesYearSchema).min(1),
    statewide: StatewideSchema,
    /** The six funding units, of which `statewide` is the first. See {@link FundingUnitsSchema}. */
    funding_units: FundingUnitsSchema.nullable(),
    checkpoints: z.array(CheckpointSchema),
    /** The drafts this repository holds, ordered by slug. See {@link DraftSchema}. */
    drafts: z.array(DraftSchema),
    /** `null` disables the band: this feed cannot be projected. */
    projection: ProjectionMetaSchema.nullable(),
    /** `null` means the feed can only be shown in nominal dollars. */
    deflator: DeflatorSchema.nullable(),
    /** Where Ohio sits among the states. `null` if the Census fixture is absent. */
    national: NationalSchema.nullable(),
    /** The survey year by year, oldest first. Empty if the panel is absent. */
    history: z.array(HistoryYearSchema),
    /** What the General Assembly appropriated, by fiscal year, oldest first. Empty if absent. */
    appropriations: z.array(AppropriationYearSchema),
    /** The lines themselves, with the act that created each. Empty if absent. */
    appropriation_lines: z.array(AppropriationLineSchema),
    /** The meal-program poverty share by October, oldest first. Empty if absent. */
    meal_program: z.array(MealProgramYearSchema),
    /**
     * The whole casino county student fund, fiscal year by fiscal year.
     *
     * **Every district the Department of Taxation pays** — about a thousand, because R.C. 5753.11
     * counts community schools, STEM schools and joint vocational districts as public school
     * districts. Summing `casino` across `districts` gives 87% of this, and the missing 13% is not
     * a rounding error: it is the part of the fund that goes to a population this feed does not
     * carry.
     */
    casino: z.array(CasinoYearSchema),
    house_districts: z.array(HouseDistrictSchema),
    /** The same for the Senate: 33 seats, each exactly three House districts. */
    senate_districts: z.array(HouseDistrictSchema),
    districts: z.array(DistrictSchema).min(1),
  })
  .strict();

export type DistrictOutcome = z.infer<typeof DistrictOutcomeSchema>;
export type OutcomeStatewide = z.infer<typeof OutcomeStatewideSchema>;
export type FinanceYear = z.infer<typeof FinanceYearSchema>;
export type BaseCostBuildUp = z.infer<typeof BaseCostBuildUpSchema>;
export type PropertyTaxYear = z.infer<typeof PropertyTaxYearSchema>;
export type MillageAnalysis = z.infer<typeof MillageAnalysisSchema>;
export type RegimeCounterfactual = z.infer<typeof RegimeCounterfactualSchema>;
export type SpendingByFunction = z.infer<typeof SpendingByFunctionSchema>;
export type District = z.infer<typeof DistrictSchema>;
export type Statewide = z.infer<typeof StatewideSchema>;
export type StateFinance = z.infer<typeof StateFinanceSchema>;
export type National = z.infer<typeof NationalSchema>;
export type HistoryYear = z.infer<typeof HistoryYearSchema>;
export type MealProgramYear = z.infer<typeof MealProgramYearSchema>;
export type AppropriationYear = z.infer<typeof AppropriationYearSchema>;
export type AppropriationLine = z.infer<typeof AppropriationLineSchema>;
export type Deflator = z.infer<typeof DeflatorSchema>;
export type PolicyShape = z.infer<typeof PolicyShapeSchema>;
export type Checkpoint = z.infer<typeof CheckpointSchema>;
export type Draft = z.infer<typeof DraftSchema>;
export type DraftProvision = z.infer<typeof DraftProvisionSchema>;
export type ForecastCheckpoint = z.infer<typeof ForecastCheckpointSchema>;
export type ProjectionBias = z.infer<typeof ProjectionBiasSchema>;
export type ProjectionMeta = z.infer<typeof ProjectionMetaSchema>;
export type FundingUnitProgramme = z.infer<typeof FundingUnitProgrammeSchema>;
export type FundingUnit = z.infer<typeof FundingUnitSchema>;
export type NonpublicSupportLine = z.infer<typeof NonpublicSupportLineSchema>;
export type NonpublicFederal = z.infer<typeof NonpublicFederalSchema>;
export type NonpublicSupport = z.infer<typeof NonpublicSupportSchema>;
export type NonpublicOctober = z.infer<typeof NonpublicOctoberSchema>;
export type NonpublicRate = z.infer<typeof NonpublicRateSchema>;
export type NonpublicPlacement = z.infer<typeof NonpublicPlacementSchema>;
export type NonpublicSchool = z.infer<typeof NonpublicSchoolSchema>;
export type FundingUnits = z.infer<typeof FundingUnitsSchema>;
export type Designated = z.infer<typeof DesignatedSchema>;
export type SeriesYear = z.infer<typeof SeriesYearSchema>;
export type Bundle = z.infer<typeof BundleSchema>;
