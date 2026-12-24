# Additional literal transport cases

The existing 429 named HTTP bindings and 30 partial helper mappings remain unchanged. These independent source fixtures test exact portable assertions and native transport ownership, not live provider availability or every Python runtime condition.

| Source inventory | Native fixtures | Pinned source test definitions |
| --- | ---: | ---: |
| [Strict stable explicit SSE](PinnedStrictStableSseCases.json) | 8 | 32 |
| [Warning-wrapped empty-path preflight](PinnedWarningPathCases.json) | 60 | 86 partial |
| [Binary and raw/open transport](PinnedBinaryCases.json) | 20 | 66 (48 whole,18 partial) |
| [Agent session SSE](PinnedAgentSessionSseCases.json) | 2 | 10 |

The exact warning-wrapped path tests verify each pinned empty identifier and field-specific diagnostic before dispatch. They remain partial because Python runtime deprecation warning behavior has not been emulated. Binary fixtures exercise exact URI, Accept, raw body JSON-byte equality and owned response read/closure. The deprecated Files text alias retains its separate JSON Accept and raw/open native alternatives; no Python encoding or warning claim. Agent event streams are separate from retired hosted Assistants. No real provider credentials or network service are used.

The four matrices contribute 194 audited source rows, including two prior partial SSE row upgrades. Count only actual tested rows and deduplicate against the current [evidence ledger](BehaviorEvidence.json); no route-name inflation.
