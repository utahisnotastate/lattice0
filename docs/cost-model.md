# Cost model

`lattice0.tco` is a spreadsheet in code: it compares three years of running a fleet of JVM services against a hypothetical Lattice 0 runtime.

> **Read this first.** The Lattice 0 side has never been measured, because the runtime doesn't exist yet. Every Lattice 0 input below is an assumption. The model is useful for asking "what would have to be true for this to pay off?", not for quoting savings.

## What it adds up

For each side, per year:

- **Steady-state compute**: pods × (vCPU × $/vCPU-hr + GB × $/GB-hr) × 8,760 h
- **Cold starts**: services × deploys/yr × cold-start minutes / 60 × vCPU during start × $/vCPU-hr
- **Maintenance**: services × engineer-hours/yr × $/hr

Lattice 0 also pays a one-time **migration** cost: services × migration hours × $/hr.

## Default inputs

| Input | JVM | Lattice 0 (assumed) |
|---|---|---|
| vCPU per pod | 2.0 | 0.5 |
| GB per pod | 4.0 | 0.25 |
| Cold start (minutes) | 4.0 | 0.15 |
| vCPU during cold start | 4.0 | 2.0 |
| Maintenance hrs / service / yr | 35 | 6 |

Shared: 1,000 services, 4 replicas, $0.04/vCPU-hr, $0.005/GB-hr, $125/engineer-hr, 600 deploys/service/yr, 40 migration hrs/service.

With these, the model prints a 3-year JVM cost of $23.66M, a Lattice 0 cost of $9.48M including migration, and a 9.4-month payback. **The largest share of the yearly gap (about 57%) comes from the assumed maintenance hours (35 vs 6)**, so that is the assumption to challenge first.

## Use your own numbers

```bash
python3 -m lattice0.tco --services 200 --replicas 3 --eng-hr-usd 95 --migration-hrs 80
```

Or in Python, override anything, including the profiles:

```python
from lattice0.tco import Assumptions, Profile, compute_fleet_tco
pessimistic = Profile(vcpu_per_pod=1.5, gb_per_pod=2.0, cold_start_min=0.5, cold_start_vcpu=2.0, maint_hrs_per_service_yr=30)
print(compute_fleet_tco(Assumptions(lattice0=pessimistic)))
```

With that pessimistic profile the 3-year difference drops to about $47K and payback stretches to 35.7 months, which shows how sensitive the result is to the assumptions.

If Lattice 0 doesn't save money per year, `payback_months` is `None`.
