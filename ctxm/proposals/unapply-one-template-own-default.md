# unapply --template with an own part reading the leaving template's default
Proposed by: foundation-worker, task REQ-011-2C-own-part-defaults (2026-11-22)

Proposed: `unapply --template <name>` with another template staying is refused with a bare render error when an own part reads a default only the leaving template declares (probe P6); either advice to set the value on a draft first, or a decision on what should happen. Outside requirement 3, which is about every template.
