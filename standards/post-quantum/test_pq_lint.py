import tempfile
import unittest
from pathlib import Path

import pq_lint


def run(files: dict[str, str], allow=()):
    with tempfile.TemporaryDirectory() as d:
        for name, text in files.items():
            p = Path(d) / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text)
        return pq_lint.scan(Path(d), set(allow))


def rules(findings):
    return {(f[0], f[1]) for f in findings}


class Lint(unittest.TestCase):
    def test_ring_provider_fails(self):
        f = run({"Cargo.toml": '[dependencies]\nrustls = { version = "0.23", features = ["ring", "std"] }\n'})
        self.assertIn(("FAIL", "ring-provider"), rules(f))

    def test_aws_lc_rs_passes(self):
        f = run({"Cargo.toml": '[dependencies]\nrustls = { version = "0.23", features = ["aws_lc_rs", "prefer-post-quantum"] }\nreqwest = { version = "0.13", features = ["rustls"] }\n'})
        self.assertEqual(f, [])

    def test_reqwest_012_rustls_tls_fails_but_013_passes(self):
        old = run({"Cargo.toml": '[dependencies]\nreqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] }\n'})
        self.assertIn(("FAIL", "reqwest-ring"), rules(old))
        new = run({"Cargo.toml": '[dependencies]\nreqwest = { version = "0.13", features = ["rustls"] }\n'})
        self.assertEqual(new, [])

    def test_pre_standard_kyber_fails(self):
        f = run({"c/Cargo.toml": '[dependencies]\npqcrypto-kyber = "0.8"\n'})
        self.assertIn(("FAIL", "pre-standard-pq"), rules(f))

    def test_workspace_and_target_tables_are_read(self):
        f = run({"Cargo.toml": '[workspace.dependencies]\nrustls = { version = "0.23", features = ["ring"] }\n'})
        self.assertIn(("FAIL", "ring-provider"), rules(f))

    def test_node_floor_warns(self):
        f = run({"package.json": '{"engines": {"node": ">=20"}}'})
        self.assertEqual(rules(f), {("WARN", "node-floor")})
        self.assertEqual(run({"package.json": '{"engines": {"node": ">=24"}}'}), [])

    def test_allow_waives_a_rule(self):
        f = run({"Cargo.toml": '[dependencies]\nrustls = { version = "0.23", features = ["ring"] }\n'}, allow=["ring-provider"])
        self.assertEqual(f, [])

    def test_skips_target_and_node_modules(self):
        f = run({"target/x/Cargo.toml": '[dependencies]\npqcrypto-kyber = "1"\n', "node_modules/a/package.json": '{"engines":{"node":">=8"}}'})
        self.assertEqual(f, [])

    def test_exit_code(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "Cargo.toml").write_text('[dependencies]\nrustls = { version = "0.23", features = ["ring"] }\n')
            self.assertEqual(pq_lint.main([d]), 1)
            self.assertEqual(pq_lint.main([d, "--allow", "ring-provider"]), 0)


if __name__ == "__main__":
    unittest.main()
