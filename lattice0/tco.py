"""Back-of-envelope 3-year fleet cost model: JVM services vs. a hypothetical
Lattice 0 runtime.

Every per-service figure for Lattice 0 (cores, memory, cold-start minutes,
maintenance hours, migration hours) is an assumption, not a measurement.
They are exposed as parameters so you can plug in your own numbers.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass, fields

HOURS_PER_YEAR = 8760.0


@dataclass(frozen=True)
class Profile:
    vcpu_per_pod: float
    gb_per_pod: float
    cold_start_min: float
    cold_start_vcpu: float
    maint_hrs_per_service_yr: float


@dataclass(frozen=True)
class Assumptions:
    n_services: int = 1000
    replicas: int = 4
    vcpu_hr_usd: float = 0.04
    gb_hr_usd: float = 0.005
    eng_hr_usd: float = 125.0
    deploys_per_service_yr: float = 600.0
    migration_hrs_per_service: float = 40.0
    jvm: Profile = Profile(2.0, 4.0, 4.0, 4.0, 35.0)
    lattice0: Profile = Profile(0.5, 0.25, 0.15, 2.0, 6.0)


@dataclass(frozen=True)
class TcoSummary:
    jvm_3yr_usd: float
    lattice0_3yr_usd: float
    net_3yr_savings_usd: float
    payback_months: float | None  # None when Lattice 0 never pays back


def _annual_cost(a: Assumptions, p: Profile) -> float:
    pods = a.n_services * a.replicas
    steady = pods * (p.vcpu_per_pod * a.vcpu_hr_usd + p.gb_per_pod * a.gb_hr_usd) * HOURS_PER_YEAR
    cold = a.n_services * a.deploys_per_service_yr * (p.cold_start_min / 60.0) * p.cold_start_vcpu * a.vcpu_hr_usd
    maint = a.n_services * p.maint_hrs_per_service_yr * a.eng_hr_usd
    return steady + cold + maint


def compute_fleet_tco(a: Assumptions = Assumptions()) -> TcoSummary:
    if a.n_services <= 0 or a.replicas <= 0:
        raise ValueError("n_services and replicas must be positive")
    for f in fields(a):
        v = getattr(a, f.name)
        if isinstance(v, (int, float)) and v < 0:
            raise ValueError(f"{f.name} must be non-negative")
    jvm_yr = _annual_cost(a, a.jvm)
    lat_yr = _annual_cost(a, a.lattice0)
    migration = a.n_services * a.migration_hrs_per_service * a.eng_hr_usd
    annual_saving = jvm_yr - lat_yr
    payback = round(migration / annual_saving * 12.0, 1) if annual_saving > 0 else None
    return TcoSummary(
        jvm_3yr_usd=round(jvm_yr * 3.0, 2),
        lattice0_3yr_usd=round(migration + lat_yr * 3.0, 2),
        net_3yr_savings_usd=round(jvm_yr * 3.0 - (migration + lat_yr * 3.0), 2),
        payback_months=payback,
    )


def main(argv: list[str] | None = None) -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--services", type=int, default=Assumptions.n_services)
    ap.add_argument("--replicas", type=int, default=Assumptions.replicas)
    ap.add_argument("--eng-hr-usd", type=float, default=Assumptions.eng_hr_usd)
    ap.add_argument("--migration-hrs", type=float, default=Assumptions.migration_hrs_per_service)
    args = ap.parse_args(argv)
    s = compute_fleet_tco(
        Assumptions(
            n_services=args.services,
            replicas=args.replicas,
            eng_hr_usd=args.eng_hr_usd,
            migration_hrs_per_service=args.migration_hrs,
        )
    )
    payback = f"{s.payback_months} months" if s.payback_months is not None else "never"
    print("Model output from assumed inputs (not measured):")
    print(f"  JVM 3-year:       ${s.jvm_3yr_usd:,.2f}")
    print(f"  Lattice 0 3-year: ${s.lattice0_3yr_usd:,.2f}")
    print(f"  Difference:       ${s.net_3yr_savings_usd:,.2f}")
    print(f"  Payback:          {payback}")


if __name__ == "__main__":
    main()
