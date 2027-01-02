# Zenodo release draft — taiwan-gov-data-mcp v1.1.1 (DO NOT RELEASE YET)

Status: prepared 2027-01-02. Waiting for the repository switch to be enabled at
https://zenodo.org/account/settings/github/ — releasing before that would miss
Zenodo archiving. After the switch is on, publish tag v1.1.1 with the assets
below, then record the concept/version DOI in README badge, CITATION.cff and
codemeta.json.

## Release notes (draft)

Taiwan government open data MCP server (41 tools): English tool examples 41/41, demo GIF, Langflow components + MCP client setup, Glama badge, resilience/civic-tech positioning, codemeta/CITATION/llms-full discovery metadata. Documentation and distribution release; tool behavior unchanged. 38/41 tools read-only, writes gated.

## Assets checklist (same flow as taiwan-water-hub v1.9.1)

- [ ] release binary `taiwan-gov-data-mcp`
- [ ] `SHA256SUMS.txt`
- [ ] cosign bundle `taiwan-gov-data-mcp.bundle` + `cosign.pub` (key in ~/.config/cosign/, mode 600)
- [ ] tag `v1.1.1` on the version-bump commit, GitHub Release published after Zenodo switch is on
- [ ] verify Zenodo record + DOI, then badge/CITATION/codemeta commit
