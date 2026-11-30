# A saved test for the clock-signed-object guard
Proposed by: inspector, task `REQ-010-7J-e2e-layout-paths` r1.

A saved test that a head helper refuses a library holding a clock-signed commit, with the guard's own words (`#[should_panic(expected = "signed by the clock")]`). The guard has no test, finding 1 shows it can stop working without any test noticing, and adding one changes the test count, which this item's done-when holds fixed.
