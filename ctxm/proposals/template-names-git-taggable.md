# Proposal: refuse template names git cannot tag, at creation
From: foundation-worker, task REQ-010-3A-version-model (2026-11-22). For the owner (changes name rules).

Proposed: decide whether a template name that git refuses as a tag name (a space, `~`, a segment ending in `.lock`) should be refused when the template is created, not only at its release (3G refuses it then). Why: today such a template can be made and used but never released.
