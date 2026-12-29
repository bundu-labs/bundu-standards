"""Run: python3 -m unittest discover register/tools"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import custom_formats as cf

REG = cf.Register()
HEAD = """
prefixes: {bundu: "https://vocab.bundu.org/", schema: "http://schema.org/", nyuchi: "https://schema.nyuchi.com/canonical/", dpv: "https://w3id.org/dpv#", as: "https://www.w3.org/ns/activitystreams#", ical: "http://www.w3.org/2002/12/cal/ical#", workos: "https://workos.com/docs/reference/"}
"""


def model(body: str, base: str | None = None) -> cf.Report:
    before = cf.scan_model({"m.yaml": HEAD + base}, REG) if base is not None else cf.scan_model({}, REG)
    return cf.compare(cf.scan_model({"m.yaml": HEAD + body}, REG), before)


def api(schemas: dict, base: dict | None = None) -> cf.Report:
    doc = lambda s: {"a.json": json.dumps({"components": {"schemas": s}})}
    return cf.compare(cf.scan_openapi(doc(schemas), REG), cf.scan_openapi(doc(base or {}), REG))


def found(report: cf.Report) -> list[tuple]:
    return sorted((f.kind, f.record, f.name) for f in report.new)


# A schema.org type on the record, and fields of our own underneath: the case a type name alone lets through.
OLD_CONSENT = """
classes:
  Consent: {class_uri: "schema:AuthorizeAction", slots: [consentPurpose, consentSender, consentStatus, personId]}
slots:
  consentPurpose: {annotations: {platform_only: true, mongo_name: purpose}}
  consentSender: {slot_uri: "schema:sender", annotations: {mongo_name: sender}}
  consentStatus: {range: ConsentStatus, annotations: {platform_only: true}}
  personId: {annotations: {platform_only: true}}
enums:
  ConsentStatus: {permissible_values: {asked: {}, "yes": {}, "no": {}}}
"""


class ModelTests(unittest.TestCase):
    def test_a_type_name_alone_proves_nothing(self):
        self.assertEqual(found(model(OLD_CONSENT)), [("custom", "Consent", "consentPurpose"), ("custom", "Consent", "consentStatus")])

    def test_what_was_there_before_is_not_new(self):
        r = model(OLD_CONSENT, OLD_CONSENT)
        self.assertEqual((r.new, r.before, r.touched), ([], 2, {}))

    def test_a_record_that_had_gaps_and_is_edited_is_shown(self):
        r = model(OLD_CONSENT.replace("range: ConsentStatus,", "range: ConsentStatus, required: true,"), OLD_CONSENT)
        self.assertEqual((r.new, r.touched), ([], {"Consent": 2}))

    def test_an_own_field_with_a_reason_passes_and_the_reason_is_shown(self):
        r = model('classes: {R: {class_uri: "schema:Person", slots: [x]}}\nslots: {x: {annotations: {no_standard: "A counter only our own job reads."}}}')
        self.assertEqual((r.new, r.reasons), ([], {"R.x": "A counter only our own job reads."}))

    def test_one_word_is_not_a_reason(self):
        r = model('classes: {R: {class_uri: "schema:Person", slots: [x]}}\nslots: {x: {annotations: {no_standard: internal}}}')
        self.assertEqual(found(r), [("custom", "R", "x")])

    def test_a_reason_on_the_record_covers_its_fields(self):
        r = model('classes: {R: {annotations: {no_standard: "A lock our own job takes and drops."}, slots: [x]}}\nslots: {x: {}}')
        self.assertEqual(r.new, [])

    def test_a_standard_by_register_id(self):
        body = 'classes: {{R: {{class_uri: "schema:Person", slots: [x]}}}}\nslots: {{x: {{annotations: {{standard: {}}}}}}}'
        self.assertEqual(model(body.format("iso_4217")).new, [])
        self.assertEqual(found(model(body.format("iso_9999"))), [("unlisted", "R", "x")])

    def test_a_standard_on_the_type_counts_for_the_field(self):
        r = model('classes: {R: {class_uri: "schema:Person", slots: [x]}}\nslots: {x: {range: Cur}}\ntypes: {Cur: {annotations: {standard: iso_4217}}}')
        self.assertEqual(r.new, [])

    def test_a_name_the_standard_does_not_have(self):
        r = model(
            'classes: {R: {class_uri: "schema:OnlineCommunityGroup", slots: [x]}}\nslots: {x: {slot_uri: "schema:paymentDue", annotations: {mongo_name: paymentDue}}}'
        )
        self.assertEqual(found(r), [("unknown", "R", ""), ("unknown", "R", "x")])

    def test_a_name_bundu_has_not_published(self):
        body = 'classes: {{R: {{class_uri: "bundu:{}"}}}}'
        self.assertEqual(found(model(body.format("NotATermAtAll"))), [("unknown", "R", "")])
        for term in ("Community", "Nhimbe", "Manga", "Mantis"):
            self.assertEqual(model(body.format(term)).new, [], term)
        beside = 'classes: {{R: {{class_uri: "schema:Organization", annotations: {{additional_type: "https://vocab.bundu.org/{}"}}}}}}'
        self.assertEqual(found(model(beside.format("Circle"))), [("unknown", "R", "")])
        self.assertEqual(model(beside.format("Community")).new, [])
        # A proposed name that was there before stops nothing until it is changed.
        self.assertEqual(model(body.format("Circle"), body.format("Circle")).new, [])

    def test_a_vendor_is_not_a_standard(self):
        r = model('classes: {R: {class_uri: "schema:Person", slots: [x]}}\nslots: {x: {exact_mappings: ["workos:user"]}}')
        self.assertEqual(found(r), [("custom", "R", "x")])

    def test_a_term_under_our_own_name(self):
        body = 'classes: {{R: {{class_uri: "schema:Person", slots: [x]}}}}\nslots: {{x: {{slot_uri: "schema:startDate", annotations: {{mongo_name: {}{}}}}}}}'
        self.assertEqual(found(model(body.format("joinedAt", ""))), [("renamed", "R", "x")])
        self.assertEqual(model(body.format("startDate", "")).new, [])
        owed = model(body.format("joinedAt", ', naming_debt: "Live apps read joinedAt; rename with v4."'))
        self.assertEqual((owed.new, list(owed.reasons)), ([], ["R.x"]))

    def test_an_id_of_another_record_is_no_format(self):
        r = model('classes: {R: {class_uri: "schema:Event", slots: [placeId]}}\nslots: {placeId: {slot_uri: "schema:location"}}')
        self.assertEqual(r.new, [])

    def test_order_statuses_of_our_own(self):
        body = 'classes: {{O: {{class_uri: "schema:Order", slots: [orderStatus]}}}}\nslots: {{orderStatus: {{slot_uri: "schema:orderStatus", range: S}}}}\nenums: {{S: {{permissible_values: {{{}: {{}}}}}}}}'
        self.assertEqual(found(model(body.format("fulfilled"))), [("values", "O", "orderStatus")])
        self.assertEqual(model(body.format("OrderDelivered")).new, [])

    def test_a_new_record_that_takes_an_old_field_is_shown_and_not_flagged(self):
        r = model(OLD_CONSENT.replace("slots:\n", '  B: {class_uri: "schema:Person", slots: [consentPurpose]}\nslots:\n', 1), OLD_CONSENT)
        self.assertEqual((r.new, [(f.record, f.name) for f in r.reused]), ([], [("B", "consentPurpose")]))

    def test_an_inherited_field_is_one_thing_to_settle(self):
        r = model('classes: {A: {class_uri: "schema:Person", slots: [x]}, B: {is_a: A, class_uri: "schema:Person"}}\nslots: {x: {}}')
        self.assertEqual(found(r), [("custom", "A", "x")])


API_CONSENT = {"ConsentRequest": {"properties": {"purpose": {"type": "string"}, "sender": {"type": "string"}, "status": {"enum": ["asked", "yes"]}}}}


class ApiTests(unittest.TestCase):
    def test_an_answer_in_our_own_words_is_caught(self):
        self.assertEqual(found(api(API_CONSENT)), [("custom", "ConsentRequest", "purpose"), ("values", "ConsentRequest", "status")])

    def test_a_standards_own_names_need_no_statement(self):
        r = api(
            {
                "E": {
                    "properties": {
                        "startDate": {},
                        "hasConsentStatus": {},
                        "email_verified": {},
                        "eventStatus": {"enum": ["https://schema.org/EventCancelled"]},
                    }
                }
            }
        )
        self.assertEqual(r.new, [])

    def test_a_json_ld_context_says_what_a_name_is(self):
        ctx = {"schema": "http://schema.org/", "begins": "schema:startDate", "bogus": {"@id": "schema:startsWhen"}}
        r = api({"E": {"x-jsonld-context": ctx, "x-jsonld-type": "schema:Event", "properties": {"begins": {}, "bogus": {}}}})
        self.assertEqual(found(r), [("unknown", "E", "bogus")])

    def test_no_standard_needs_a_reason(self):
        with_null = {"x-jsonld-context": {"seen": None}, "properties": {"seen": {}}}
        self.assertEqual(found(api({"E": with_null})), [("custom", "E", "seen")])
        with_null["properties"]["seen"]["$comment"] = "no standard: how often our own cache was hit"
        self.assertEqual(api({"E": with_null}).new, [])

    def test_a_record_may_name_a_whole_standard_from_the_register(self):
        url = REG.standards["openapi"]["url"]
        r = api({"E": {"externalDocs": {"url": url}, "properties": {"anything": {}}}})
        self.assertEqual((r.new, r.claims), ([], {"E": "openapi"}))
        r = api({"E": {"externalDocs": {"url": "https://example.com/ours"}, "properties": {"startDate": {}}}})
        self.assertEqual(found(r), [("unlisted", "E", "")])

    def test_a_field_that_holds_records_is_read_through(self):
        r = api({"L": {"properties": {"calendars": {"type": "array", "items": {"properties": {"theme": {}}}}}}})
        self.assertEqual(found(r), [("custom", "L.calendars", "theme")])

    def test_a_reason_on_a_record_covers_what_is_inside_it(self):
        inner = {"type": "array", "items": {"properties": {"theme": {}}}}
        self.assertEqual(api({"L": {"$comment": "no standard: what one screen of ours shows", "properties": {"calendars": inner}}}).new, [])

    def test_only_the_new_field_of_an_old_record(self):
        old = {"R": {"properties": {"purpose": {}}}}
        self.assertEqual(found(api({"R": {"properties": {"purpose": {}, "mayAsk": {}}}}, old)), [("custom", "R", "mayAsk")])


class CommandTests(unittest.TestCase):
    def test_it_reports_by_default_and_fails_only_when_told_to(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            git = lambda *a: subprocess.run(["git", "-C", d, "-c", "user.name=t", "-c", "user.email=t@example.com", *a], check=True, capture_output=True)
            git("init", "-q")
            (root / "a").mkdir()
            f = root / "a" / "openapi.json"
            f.write_text(json.dumps({"components": {"schemas": {"R": {"properties": {"name": {}}}}}}))
            git("add", ".")
            git("commit", "-qm", "one")
            f.write_text(json.dumps({"components": {"schemas": {"R": {"properties": {"name": {}, "mayAsk": {}}}}}}))
            args = ["--root", d, "--base", "HEAD", "--openapi", "*/openapi.json", "--summary", str(root / "s.md")]
            self.assertEqual(cf.main(args), 0)
            self.assertIn("mayAsk", (root / "s.md").read_text())
            self.assertEqual(cf.main([*args, "--block"]), 1)

    def test_a_pattern_that_matches_nothing_is_an_error(self):
        with tempfile.TemporaryDirectory() as d, self.assertRaises(SystemExit):
            cf.main(["--root", d, "--all", "--model", "gone/*.yaml"])


class VocabularyTests(unittest.TestCase):
    def test_every_vocabulary_has_its_terms(self):
        for v in REG.vocabularies:
            self.assertTrue(v["namespaces"], v["standard"])
        schema = next(v["terms"] for v in REG.vocabularies if v["standard"] == "schema_org")
        self.assertIn("Event", schema.known)
        self.assertIn("OrderDelivered", schema.values["orderStatus"])
        self.assertNotIn("serviceType", schema.values)

    def test_our_own_terms_are_the_ones_the_site_serves(self):
        ours = next(v["terms"] for v in REG.vocabularies if v["standard"] == "vocab_bundu")
        terms = (cf.REGISTER.parent / "src" / "terms.rs").read_text().split("pub const TERMS", 1)[1].split("\n];", 1)[0]
        self.assertEqual(len(ours.known), terms.count("\n        id: "))
        with self.assertRaises(ValueError):
            cf.published("nothing here")


if __name__ == "__main__":
    unittest.main()
