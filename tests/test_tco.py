import unittest

from lattice0.tco import Assumptions, Profile, compute_fleet_tco


class TcoTests(unittest.TestCase):
    def test_default_assumptions_match_original_script(self):
        s = compute_fleet_tco()
        self.assertEqual(s.jvm_3yr_usd, 23_656_200.00)
        self.assertEqual(s.lattice0_3yr_usd, 9_484_160.00)
        self.assertEqual(s.net_3yr_savings_usd, 14_172_040.00)
        self.assertEqual(s.payback_months, 9.4)

    def test_identical_profiles_never_pay_back(self):
        p = Profile(1.0, 1.0, 1.0, 1.0, 10.0)
        s = compute_fleet_tco(Assumptions(jvm=p, lattice0=p))
        self.assertIsNone(s.payback_months)
        self.assertLess(s.net_3yr_savings_usd, 0)

    def test_scales_linearly_with_services(self):
        a = compute_fleet_tco(Assumptions(n_services=10))
        b = compute_fleet_tco(Assumptions(n_services=20))
        self.assertAlmostEqual(b.jvm_3yr_usd, 2 * a.jvm_3yr_usd, places=2)

    def test_rejects_bad_inputs(self):
        with self.assertRaises(ValueError):
            compute_fleet_tco(Assumptions(n_services=0))
        with self.assertRaises(ValueError):
            compute_fleet_tco(Assumptions(replicas=-1))
        with self.assertRaises(ValueError):
            compute_fleet_tco(Assumptions(eng_hr_usd=-5))


if __name__ == "__main__":
    unittest.main()
