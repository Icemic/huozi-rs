# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## v0.31.0 (2026-12-27)

### Chore

 - <csr-id-80a31e2acd0e6d128491c60c75f0d29f9b3fd109/> upgrade tiqian to 0.13

### Documentation

 - <csr-id-dd2832538cf7ef46428f1ead7a6955a14f85a5aa/> document ellipsis behavior and validation results
 - <csr-id-abf2ad92923063acf19d0e6d22ca1efef5153222/> document static layout ellipsis support

### New Features

 - <csr-id-45976c5e79a1f4833b774a8429493745221bf29a/> add static ellipsis gallery and verify editor isolation
 - <csr-id-2d32f7e0f01748ea5a1ea5679c865cf2a60d8e34/> preserve partial lines and block ellipses across paragraphs
 - <csr-id-77de3f54d8a3023ec57408ffdd06688a34d597d4/> render ellipsis markers and expose truncation metadata
 - <csr-id-df9cab1c693776d95df57234ad07b89de40bfc13/> add static layout line limits and ellipsis markers

### Performance

 - <csr-id-422d2231aa822e630a94a9757db183cdae74de3e/> reduce layout replay allocations and glyph cloning
 - <csr-id-7422d05e6831d1e0d8923ca8e805b974502db451/> reuse positioned layer fragments during layout output

### Test

 - <csr-id-d99f1ef35065d7369404a1a9674d92bc77049876/> remove ellipsis config serialization coverage

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 10 commits contributed to the release.
 - 5 days passed between releases.
 - 10 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Upgrade tiqian to 0.13 ([`80a31e2`](https://github.com/Icemic/huozi-rs/commit/80a31e2acd0e6d128491c60c75f0d29f9b3fd109))
    - Reduce layout replay allocations and glyph cloning ([`422d223`](https://github.com/Icemic/huozi-rs/commit/422d2231aa822e630a94a9757db183cdae74de3e))
    - Reuse positioned layer fragments during layout output ([`7422d05`](https://github.com/Icemic/huozi-rs/commit/7422d05e6831d1e0d8923ca8e805b974502db451))
    - Remove ellipsis config serialization coverage ([`d99f1ef`](https://github.com/Icemic/huozi-rs/commit/d99f1ef35065d7369404a1a9674d92bc77049876))
    - Document ellipsis behavior and validation results ([`dd28325`](https://github.com/Icemic/huozi-rs/commit/dd2832538cf7ef46428f1ead7a6955a14f85a5aa))
    - Document static layout ellipsis support ([`abf2ad9`](https://github.com/Icemic/huozi-rs/commit/abf2ad92923063acf19d0e6d22ca1efef5153222))
    - Add static ellipsis gallery and verify editor isolation ([`45976c5`](https://github.com/Icemic/huozi-rs/commit/45976c5e79a1f4833b774a8429493745221bf29a))
    - Preserve partial lines and block ellipses across paragraphs ([`2d32f7e`](https://github.com/Icemic/huozi-rs/commit/2d32f7e0f01748ea5a1ea5679c865cf2a60d8e34))
    - Render ellipsis markers and expose truncation metadata ([`77de3f5`](https://github.com/Icemic/huozi-rs/commit/77de3f54d8a3023ec57408ffdd06688a34d597d4))
    - Add static layout line limits and ellipsis markers ([`df9cab1`](https://github.com/Icemic/huozi-rs/commit/df9cab1c693776d95df57234ad07b89de40bfc13))
</details>

## v0.30.1 (2026-12-22)

### New Features

 - <csr-id-bc0992c5e2f14366ac3077d3c56986e8332b6080/> re-export text geometry types

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 day passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.30.1 ([`7713962`](https://github.com/Icemic/huozi-rs/commit/77139620762a7b332b050e043346e2f7ed150237))
    - Re-export text geometry types ([`bc0992c`](https://github.com/Icemic/huozi-rs/commit/bc0992c5e2f14366ac3077d3c56986e8332b6080))
</details>

## v0.30.0 (2026-12-21)

### New Features

 - <csr-id-d467f1e596415c8d54d2fad84d33e3810a8b7323/> enable editing by default and upgrade tiqian
 - <csr-id-b96e43cd0c9ad5b1482ab4bc647d00cb91ae9757/> add rich-text markup sync and formatting toolbar
 - <csr-id-0f6185054923a326234fadc7b4055eb3025a5df7/> add rich text document editing support
 - <csr-id-70a0c100766a74e4d4e64d4222e65b1a7a4deb64/> add plain text editing support

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release.
 - 4 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.30.0 ([`b5465bc`](https://github.com/Icemic/huozi-rs/commit/b5465bc5c969f52c4a435afd4e04f66a216d5319))
    - Enable editing by default and upgrade tiqian ([`d467f1e`](https://github.com/Icemic/huozi-rs/commit/d467f1e596415c8d54d2fad84d33e3810a8b7323))
    - Add rich-text markup sync and formatting toolbar ([`b96e43c`](https://github.com/Icemic/huozi-rs/commit/b96e43cd0c9ad5b1482ab4bc647d00cb91ae9757))
    - Add rich text document editing support ([`0f61850`](https://github.com/Icemic/huozi-rs/commit/0f6185054923a326234fadc7b4055eb3025a5df7))
    - Add plain text editing support ([`70a0c10`](https://github.com/Icemic/huozi-rs/commit/70a0c100766a74e4d4e64d4222e65b1a7a4deb64))
</details>

## v0.29.0 (2026-12-17)

### Chore

 - <csr-id-76a10be49b3b55a153e5f49a5362f2df66c0c0ff/> upgrade tiqian to 0.11 and use WesternText role
 - <csr-id-7051238d978ece17b5ae0492ef94c383dc10aafa/> upgrade egui dependencies to 0.38

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 9 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.29.0 ([`d8d461d`](https://github.com/Icemic/huozi-rs/commit/d8d461d0c9b53c4986285742b3964f770d337fa2))
    - Upgrade tiqian to 0.11 and use WesternText role ([`76a10be`](https://github.com/Icemic/huozi-rs/commit/76a10be49b3b55a153e5f49a5362f2df66c0c0ff))
    - Upgrade egui dependencies to 0.38 ([`7051238`](https://github.com/Icemic/huozi-rs/commit/7051238d978ece17b5ae0492ef94c383dc10aafa))
</details>

## v0.28.0 (2026-12-08)

### Chore

 - <csr-id-dba8cd1c014b385947fdbba8e1508ffe40d152db/> refresh locked dependency versions

### Performance

 - <csr-id-f54b8666ebe901f7e71875ac0b47baf05ecce1fa/> optimize font backend cold paths
   Cache font variants, shape plans, and candidates; adapt batched CJK
   shaping to tiqian 0.10.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 15 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.28.0 ([`9b38ccc`](https://github.com/Icemic/huozi-rs/commit/9b38cccbc086e8eeb4ea68b026b167bb154f9b7f))
    - Refresh locked dependency versions ([`dba8cd1`](https://github.com/Icemic/huozi-rs/commit/dba8cd1c014b385947fdbba8e1508ffe40d152db))
    - Optimize font backend cold paths ([`f54b866`](https://github.com/Icemic/huozi-rs/commit/f54b8666ebe901f7e71875ac0b47baf05ecce1fa))
</details>

## v0.27.0 (2026-11-23)

### Chore

 - <csr-id-8a1972448bd3561f70b319760d0dbda32a4111b5/> update locked dependencies

### New Features

 - <csr-id-03b579eae56d7bd4f93bd70faf06c0746bb4a566/> standardize enum values as kebab-case
 - <csr-id-f42f25a383b8e63e16d5d61ad875dd1c5ea673e0/> expose full paragraph style configuration

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release.
 - 27 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.27.0 ([`a6f1a72`](https://github.com/Icemic/huozi-rs/commit/a6f1a729ca67002884dfd5b4ae92d2caa248b45f))
    - Update locked dependencies ([`8a19724`](https://github.com/Icemic/huozi-rs/commit/8a1972448bd3561f70b319760d0dbda32a4111b5))
    - Standardize enum values as kebab-case ([`03b579e`](https://github.com/Icemic/huozi-rs/commit/03b579eae56d7bd4f93bd70faf06c0746bb4a566))
    - Expose full paragraph style configuration ([`f42f25a`](https://github.com/Icemic/huozi-rs/commit/f42f25a383b8e63e16d5d61ad875dd1c5ea673e0))
</details>

## v0.26.1 (2026-10-27)

### Chore

 - <csr-id-4cea80027d5f1ea503125a5838e0b9586a62aec3/> upgrade tiqian to 0.9 and adapt shaping metadata

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.26.1 ([`ea011dc`](https://github.com/Icemic/huozi-rs/commit/ea011dcd16691999ae88595bfabd961ffcdabc5b))
    - Upgrade tiqian to 0.9 and adapt shaping metadata ([`4cea800`](https://github.com/Icemic/huozi-rs/commit/4cea80027d5f1ea503125a5838e0b9586a62aec3))
</details>

## v0.26.0 (2026-10-27)

### Chore

 - <csr-id-2ed703713437ec8e9b4b5093108e85b2d11d562b/> upgrade tiqian to 0.8
 - <csr-id-9247ebce9e17792be42688fd34889f5712b7c859/> remove font inspection examples

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 1 day passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.26.0 ([`7c7c25d`](https://github.com/Icemic/huozi-rs/commit/7c7c25dc8a2ccdda577a0a34a0bd7e7ba66bbbdc))
    - Upgrade tiqian to 0.8 ([`2ed7037`](https://github.com/Icemic/huozi-rs/commit/2ed703713437ec8e9b4b5093108e85b2d11d562b))
    - Remove font inspection examples ([`9247ebc`](https://github.com/Icemic/huozi-rs/commit/9247ebce9e17792be42688fd34889f5712b7c859))
</details>

## v0.25.0 (2026-10-26)

### Chore

 - <csr-id-f4b63173cd9c377df56ac786858c5fc1865f55a9/> remove unused WidgetType import
 - <csr-id-194dc874753b09415045765ae31cd03d8fb06f49/> upgrade harfrust and skrifa
 - <csr-id-0fbbf9cbb3414d552e9530d967e9a5b460de8f10/> upgrade egui to 0.37
 - <csr-id-fcd4e260cad154df37071e7d0d0fe2db3cd326a9/> update dependencies
 - <csr-id-7613d642c44c80df0524de122b4ecc1cba1bbaad/> update csscolorparser and lru dependencies
 - <csr-id-afe7c547a91cdda11fe60adab15c92432bd58240/> update tiqian to 0.7

### New Features

 - <csr-id-454855170122fe017e8acaab689d74f47711027e/> add whitespace, wrapping, and tab size controls

### Refactor

 - <csr-id-563b8204fa50734f16f5d3200704abcca5cfa986/> read layout decisions from layout results

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 9 commits contributed to the release over the course of 1 calendar day.
 - 24 days passed between releases.
 - 8 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.25.0 ([`808c76b`](https://github.com/Icemic/huozi-rs/commit/808c76b9d859a8a2e7b1a368d56e4922ba909bda))
    - Remove unused WidgetType import ([`f4b6317`](https://github.com/Icemic/huozi-rs/commit/f4b63173cd9c377df56ac786858c5fc1865f55a9))
    - Upgrade harfrust and skrifa ([`194dc87`](https://github.com/Icemic/huozi-rs/commit/194dc874753b09415045765ae31cd03d8fb06f49))
    - Upgrade egui to 0.37 ([`0fbbf9c`](https://github.com/Icemic/huozi-rs/commit/0fbbf9cbb3414d552e9530d967e9a5b460de8f10))
    - Update dependencies ([`fcd4e26`](https://github.com/Icemic/huozi-rs/commit/fcd4e260cad154df37071e7d0d0fe2db3cd326a9))
    - Update csscolorparser and lru dependencies ([`7613d64`](https://github.com/Icemic/huozi-rs/commit/7613d642c44c80df0524de122b4ecc1cba1bbaad))
    - Update tiqian to 0.7 ([`afe7c54`](https://github.com/Icemic/huozi-rs/commit/afe7c547a91cdda11fe60adab15c92432bd58240))
    - Read layout decisions from layout results ([`563b820`](https://github.com/Icemic/huozi-rs/commit/563b8204fa50734f16f5d3200704abcca5cfa986))
    - Add whitespace, wrapping, and tab size controls ([`4548551`](https://github.com/Icemic/huozi-rs/commit/454855170122fe017e8acaab689d74f47711027e))
</details>

## v0.24.0 (2026-10-02)

### Refactor

 - <csr-id-82478937babf967cd4371658ce90475159f320fc/> rename Latin font kind to Western

### Test

 - <csr-id-c232336e8fc8d5ad7eaeeaf6379ff4d0f2d10286/> update render snapshot

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 3 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.24.0 ([`b238984`](https://github.com/Icemic/huozi-rs/commit/b2389846ecb68cb8cfdf87caca0277c0ad977e98))
    - Rename Latin font kind to Western ([`8247893`](https://github.com/Icemic/huozi-rs/commit/82478937babf967cd4371658ce90475159f320fc))
    - Update render snapshot ([`c232336`](https://github.com/Icemic/huozi-rs/commit/c232336e8fc8d5ad7eaeeaf6379ff4d0f2d10286))
</details>

## v0.23.0 (2026-09-29)

<csr-id-7516c630561c69dbc3753e72df287f5452b64887/>
<csr-id-a0b2a6a1ba6851f0b9b4a6275f2b19e122de1c09/>

### Documentation

 - <csr-id-ea059a915cdcb7967960f054d3f6b626c8dced48/> mark text effects as supported
 - <csr-id-1b9ecdef9835de0fb3fc1acd34456c788551250b/> document interaction hit testing support

### New Features

 - <csr-id-ac457c8e66378aa8430d2d2850ac6c8c808f028a/> add scrolling to the render canvas
 - <csr-id-695bb77136f49061dae3d7fd0e794d53275fbc9f/> add rich-text geometry output and incremental rendering

### Bug Fixes

 - <csr-id-b00d1af59707c5f94a61d2e99024ee4048ccff38/> upload egui textures before updating render buffers

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 9 commits contributed to the release over the course of 4 calendar days.
 - 6 days passed between releases.
 - 7 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.23.0 ([`82c7076`](https://github.com/Icemic/huozi-rs/commit/82c70769345d955b218ceb3cc1ca57d4b0bad754))
    - Mark text effects as supported ([`ea059a9`](https://github.com/Icemic/huozi-rs/commit/ea059a915cdcb7967960f054d3f6b626c8dced48))
    - Upload egui textures before updating render buffers ([`b00d1af`](https://github.com/Icemic/huozi-rs/commit/b00d1af59707c5f94a61d2e99024ee4048ccff38))
    - Add scrolling to the render canvas ([`ac457c8`](https://github.com/Icemic/huozi-rs/commit/ac457c8e66378aa8430d2d2850ac6c8c808f028a))
    - Update docs ([`0c94726`](https://github.com/Icemic/huozi-rs/commit/0c9472681d6c6f09bcd782e2a171b83c1c6f3b80))
    - Update render example dimensions and bopomofo samples ([`7516c63`](https://github.com/Icemic/huozi-rs/commit/7516c630561c69dbc3753e72df287f5452b64887))
    - Split render controls into focused UI modules ([`a0b2a6a`](https://github.com/Icemic/huozi-rs/commit/a0b2a6a1ba6851f0b9b4a6275f2b19e122de1c09))
    - Add rich-text geometry output and incremental rendering ([`695bb77`](https://github.com/Icemic/huozi-rs/commit/695bb77136f49061dae3d7fd0e794d53275fbc9f))
    - Document interaction hit testing support ([`1b9ecde`](https://github.com/Icemic/huozi-rs/commit/1b9ecdef9835de0fb3fc1acd34456c788551250b))
</details>

## v0.22.1 (2026-09-23)

### Bug Fixes

 - <csr-id-ab5747f8bfccb0cba226354f24479d2fda096428/> restore SDF edge smoothing and inner coverage

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 day passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.22.1 ([`3baf7b8`](https://github.com/Icemic/huozi-rs/commit/3baf7b8e3b503c0ee6c3d81601fae8e987d80059))
    - Restore SDF edge smoothing and inner coverage ([`ab5747f`](https://github.com/Icemic/huozi-rs/commit/ab5747f8bfccb0cba226354f24479d2fda096428))
</details>

## v0.22.0 (2026-09-22)

<csr-id-ec85498f19a7b40d9ccaa9e6d810eaa7bcd47ddd/>
<csr-id-3a42ce888c25ee7dace2b5394716f344d73a9ba6/>
<csr-id-087586fa6679c4ca07096d690aa6061d44b7d94e/>
<csr-id-0cba03c23a5c22a80bfb988bd6d34c66259d7671/>
<csr-id-fac8ba502708badfa364246c5b60a712714343f4/>
<csr-id-161754e88db973089fe0daa307729ec09d6a0522/>

### Documentation

 - <csr-id-1358f6a926b35db83f9beecc2d12e77b5387d4ca/> update project description to reflect full functionality
 - <csr-id-0c3f16c795a041cd84171a2268d56c86899b5cae/> document optional WOFF and WOFF2 font support
 - <csr-id-3e42c0ecd75130434e58d9c38934774f0b0a21d0/> document rich-text parser behavior

### New Features

 - <csr-id-832f2a99b7001bef4b66f2a415c7e0b830a831e8/> add interaction hit testing to layout output
 - <csr-id-d67054ec72fb5f628482e88f7d40097e6f9aa435/> add paragraph alignment support
 - <csr-id-56e39810275995365d322bfbb2fec680aef5f5dc/> add CJK fallback for synthetic font styles
 - <csr-id-faeb79398714a60229a46da224c85b2b319a0232/> support synthetic font weight and style fallback
 - <csr-id-712455a85b42d455f9aa837f910528b783419d49/> improve render example rich-text styling
 - <csr-id-102adf2572d0f763a95e66a8f7bd898f503e7aef/> add font kind controls to render example
 - <csr-id-456d7bd09737a5021a0b8adae5b43902946b16a4/> prioritize fonts by declared text role
 - <csr-id-ce94532c895fda48f4ab0bfc3009c0c22048ec40/> load render example fonts from resources
 - <csr-id-4349e50d9663c6a8ad829b13a6774ca4f1a0ef4d/> add optional WOFF and WOFF2 font decoding
 - <csr-id-d59b31ac93b9129b4fb1a4a4990ac104cc0a38a9/> implement font family, weight, and italic selection
 - <csr-id-d0d31c399b4725fe2e1b26f8ac7f619d54d83ab8/> support structured rich-text parsing and Tiqian scopes

### Bug Fixes

 - <csr-id-323765905964d144425032129aff32e60a4bd5d7/> apply all text style overrides during Tiqian adaptation

### Performance

 - <csr-id-83229f7703d7383c092c2cc33583692ca861750c/> cache shaping data and glyph bounds

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 23 commits contributed to the release over the course of 3 calendar days.
 - 3 days passed between releases.
 - 22 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.22.0 ([`f048f4a`](https://github.com/Icemic/huozi-rs/commit/f048f4a62105eb0d25cb4747074e7d2b08a5c67a))
    - Add interaction hit testing to layout output ([`832f2a9`](https://github.com/Icemic/huozi-rs/commit/832f2a99b7001bef4b66f2a415c7e0b830a831e8))
    - Add paragraph alignment support ([`d67054e`](https://github.com/Icemic/huozi-rs/commit/d67054ec72fb5f628482e88f7d40097e6f9aa435))
    - Format layout flamegraph example ([`fac8ba5`](https://github.com/Icemic/huozi-rs/commit/fac8ba502708badfa364246c5b60a712714343f4))
    - Add CJK fallback for synthetic font styles ([`56e3981`](https://github.com/Icemic/huozi-rs/commit/56e39810275995365d322bfbb2fec680aef5f5dc))
    - Support synthetic font weight and style fallback ([`faeb793`](https://github.com/Icemic/huozi-rs/commit/faeb79398714a60229a46da224c85b2b319a0232))
    - Update project description to reflect full functionality ([`1358f6a`](https://github.com/Icemic/huozi-rs/commit/1358f6a926b35db83f9beecc2d12e77b5387d4ca))
    - Update render snapshots ([`161754e`](https://github.com/Icemic/huozi-rs/commit/161754e88db973089fe0daa307729ec09d6a0522))
    - Improve render example rich-text styling ([`712455a`](https://github.com/Icemic/huozi-rs/commit/712455a85b42d455f9aa837f910528b783419d49))
    - Add automated build and test workflow ([`0cba03c`](https://github.com/Icemic/huozi-rs/commit/0cba03c23a5c22a80bfb988bd6d34c66259d7671))
    - Cache shaping data and glyph bounds ([`83229f7`](https://github.com/Icemic/huozi-rs/commit/83229f7703d7383c092c2cc33583692ca861750c))
    - Add font kind controls to render example ([`102adf2`](https://github.com/Icemic/huozi-rs/commit/102adf2572d0f763a95e66a8f7bd898f503e7aef))
    - Document optional WOFF and WOFF2 font support ([`0c3f16c`](https://github.com/Icemic/huozi-rs/commit/0c3f16c795a041cd84171a2268d56c86899b5cae))
    - Prioritize fonts by declared text role ([`456d7bd`](https://github.com/Icemic/huozi-rs/commit/456d7bd09737a5021a0b8adae5b43902946b16a4))
    - Load render example fonts from resources ([`ce94532`](https://github.com/Icemic/huozi-rs/commit/ce94532c895fda48f4ab0bfc3009c0c22048ec40))
    - Add optional WOFF and WOFF2 font decoding ([`4349e50`](https://github.com/Icemic/huozi-rs/commit/4349e50d9663c6a8ad829b13a6774ca4f1a0ef4d))
    - Update test and example font paths ([`ec85498`](https://github.com/Icemic/huozi-rs/commit/ec85498f19a7b40d9ccaa9e6d810eaa7bcd47ddd))
    - Update bundled fonts and licenses ([`3a42ce8`](https://github.com/Icemic/huozi-rs/commit/3a42ce888c25ee7dace2b5394716f344d73a9ba6))
    - Move fonts and their licenses ([`087586f`](https://github.com/Icemic/huozi-rs/commit/087586fa6679c4ca07096d690aa6061d44b7d94e))
    - Implement font family, weight, and italic selection ([`d59b31a`](https://github.com/Icemic/huozi-rs/commit/d59b31ac93b9129b4fb1a4a4990ac104cc0a38a9))
    - Apply all text style overrides during Tiqian adaptation ([`3237659`](https://github.com/Icemic/huozi-rs/commit/323765905964d144425032129aff32e60a4bd5d7))
    - Document rich-text parser behavior ([`3e42c0e`](https://github.com/Icemic/huozi-rs/commit/3e42c0ecd75130434e58d9c38934774f0b0a21d0))
    - Support structured rich-text parsing and Tiqian scopes ([`d0d31c3`](https://github.com/Icemic/huozi-rs/commit/d0d31c399b4725fe2e1b26f8ac7f619d54d83ab8))
</details>

## v0.21.0 (2026-09-19)

<csr-id-8f652e341287185be3deb01585d242cd241332ed/>
<csr-id-693b3210979db9ee0804fa6f4382d246c7bb5b1a/>
<csr-id-7d045eb038b39dce7688178f60fa2bebfd3b10bd/>
<csr-id-5bc1dfad9c73d17090a104081dcc77dcf570bd38/>
<csr-id-a5388160a57e0e942413bba0cea9ed87dd9d8b12/>
<csr-id-665361884a59f82d3a527c4476290f0bd5e76e62/>

### Documentation

 - <csr-id-051186c0cd906fcf41c173b45280037ec526d94a/> document graceful degradation policy
 - <csr-id-2755fb1e29f2f629a68f517bb4db4937890e31f7/> add project architecture and agent guidelines
 - <csr-id-dc5cabc4190de9b86ba7d737d96d249fb96c1d1f/> update readme

### New Features

 - <csr-id-7c9710c33282ffa9f7b394657ca46899b7d1a703/> add configurable font fallback controls to render example

### Bug Fixes

 - <csr-id-a7acb238604503fd1500d9129c46ed67e9bbb713/> restore Huozi Send and Sync support with tiqian 0.3
 - <csr-id-15b60841ef7289ac9d045d6a929b78e835a2983a/> align glyph buffer with the SDF cutoff
 - <csr-id-fa5c38e3c9f147f4cc4febfd2def28381a74b872/> improve SDF rendering for strokes and shadows
 - <csr-id-118ba9f24a594568da78eb625686b5194f2316ee/> fmt & clippy
 - <csr-id-71d730806e9047850a787255ecd89a78e291bc43/> support multi-grid glyphs in the SDF atlas
 - <csr-id-662a2a9cd58de38d811f0f3a087cca751c044692/> use skrifa ControlBoundsPen import
 - <csr-id-dc81491e0fe043478a44c21985e9f4b5df00f69f/> replay line-end hyphens at visual line ends
 - <csr-id-f0c1cd60b68a24c9c7131ec4ba1ae6f62ad5a441/> schedule redraws after egui event handling
 - <csr-id-cdd795569e75e1a05f741a9f9b0e8cbd78ee83f2/> use Unicode scalar offsets for parser source ranges

### Performance

 - <csr-id-d31c962cbf930ebd2765511054f04743172cbe62/> use f32 for SDF calculations and improve benchmark diagnostics

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 21 commits contributed to the release over the course of 3 calendar days.
 - 20 days passed between releases.
 - 20 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.21.0 ([`9e5abe3`](https://github.com/Icemic/huozi-rs/commit/9e5abe313c892e7d39defaedf6c5b0888c9b7792))
    - Include source and documentation in package ([`8f652e3`](https://github.com/Icemic/huozi-rs/commit/8f652e341287185be3deb01585d242cd241332ed))
    - Unwrap selected font attempts in assertions ([`a538816`](https://github.com/Icemic/huozi-rs/commit/a5388160a57e0e942413bba0cea9ed87dd9d8b12))
    - Document graceful degradation policy ([`051186c`](https://github.com/Icemic/huozi-rs/commit/051186c0cd906fcf41c173b45280037ec526d94a))
    - Restore Huozi Send and Sync support with tiqian 0.3 ([`a7acb23`](https://github.com/Icemic/huozi-rs/commit/a7acb238604503fd1500d9129c46ed67e9bbb713))
    - Add project architecture and agent guidelines ([`2755fb1`](https://github.com/Icemic/huozi-rs/commit/2755fb1e29f2f629a68f517bb4db4937890e31f7))
    - Update readme ([`dc5cabc`](https://github.com/Icemic/huozi-rs/commit/dc5cabc4190de9b86ba7d737d96d249fb96c1d1f))
    - Align glyph buffer with the SDF cutoff ([`15b6084`](https://github.com/Icemic/huozi-rs/commit/15b60841ef7289ac9d045d6a929b78e835a2983a))
    - Improve SDF rendering for strokes and shadows ([`fa5c38e`](https://github.com/Icemic/huozi-rs/commit/fa5c38e3c9f147f4cc4febfd2def28381a74b872))
    - Use f32 for SDF calculations and improve benchmark diagnostics ([`d31c962`](https://github.com/Icemic/huozi-rs/commit/d31c962cbf930ebd2765511054f04743172cbe62))
    - Make SDF calculation stateless ([`693b321`](https://github.com/Icemic/huozi-rs/commit/693b3210979db9ee0804fa6f4382d246c7bb5b1a))
    - Fmt & clippy ([`118ba9f`](https://github.com/Icemic/huozi-rs/commit/118ba9f24a594568da78eb625686b5194f2316ee))
    - Support multi-grid glyphs in the SDF atlas ([`71d7308`](https://github.com/Icemic/huozi-rs/commit/71d730806e9047850a787255ecd89a78e291bc43))
    - Replace legacy font dependencies ([`7d045eb`](https://github.com/Icemic/huozi-rs/commit/7d045eb038b39dce7688178f60fa2bebfd3b10bd))
    - Use skrifa ControlBoundsPen import ([`662a2a9`](https://github.com/Icemic/huozi-rs/commit/662a2a9cd58de38d811f0f3a087cca751c044692))
    - Add configurable font fallback controls to render example ([`7c9710c`](https://github.com/Icemic/huozi-rs/commit/7c9710c33282ffa9f7b394657ca46899b7d1a703))
    - Replay line-end hyphens at visual line ends ([`dc81491`](https://github.com/Icemic/huozi-rs/commit/dc81491e0fe043478a44c21985e9f4b5df00f69f))
    - Schedule redraws after egui event handling ([`f0c1cd6`](https://github.com/Icemic/huozi-rs/commit/f0c1cd60b68a24c9c7131ec4ba1ae6f62ad5a441))
    - Cover layout entrypoints and drop obsolete punctuation tests ([`6653618`](https://github.com/Icemic/huozi-rs/commit/665361884a59f82d3a527c4476290f0bd5e76e62))
    - Migrate font extraction and layout to tiqian ([`5bc1dfa`](https://github.com/Icemic/huozi-rs/commit/5bc1dfad9c73d17090a104081dcc77dcf570bd38))
    - Use Unicode scalar offsets for parser source ranges ([`cdd7955`](https://github.com/Icemic/huozi-rs/commit/cdd795569e75e1a05f741a9f9b0e8cbd78ee83f2))
</details>

## v0.20.0 (2026-08-30)

<csr-id-4ae221f1c2522e27cb100e5b2dde63c632993a0d/>
<csr-id-a40f9eb280979677a8cd05558b2af1adeeb65634/>
<csr-id-910adf79b11336c335e25ba86674fb36da6cd134/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release.
 - 6 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.20.0 ([`fc5b6b7`](https://github.com/Icemic/huozi-rs/commit/fc5b6b70a9a568e56641ad43998a2c90727be2f2))
    - Write glyph pixels directly to texture atlas ([`4ae221f`](https://github.com/Icemic/huozi-rs/commit/4ae221f1c2522e27cb100e5b2dde63c632993a0d))
    - Write texture data from raw pixels ([`a40f9eb`](https://github.com/Icemic/huozi-rs/commit/a40f9eb280979677a8cd05558b2af1adeeb65634))
    - Replace image dependency with custom texture atlas ([`910adf7`](https://github.com/Icemic/huozi-rs/commit/910adf79b11336c335e25ba86674fb36da6cd134))
</details>

## v0.19.0 (2026-08-24)

<csr-id-42a591c2c9013ac1161f3a7fc4b5699b458a3af9/>

### New Features

 - <csr-id-143a6da895a65bddc5a6f573685b9d1307a4c9ad/> upgrade wgpu and egui dependencies

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 20 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.19.0 ([`7bc6cf1`](https://github.com/Icemic/huozi-rs/commit/7bc6cf1a7163cadb18a89e6eddf836e5db72b7f8))
    - Upgrade lru and pollster dependencies ([`42a591c`](https://github.com/Icemic/huozi-rs/commit/42a591c2c9013ac1161f3a7fc4b5699b458a3af9))
    - Upgrade wgpu and egui dependencies ([`143a6da`](https://github.com/Icemic/huozi-rs/commit/143a6da895a65bddc5a6f573685b9d1307a4c9ad))
</details>

## v0.18.1 (2026-08-04)

### Bug Fixes

 - <csr-id-82225be772a05154d91e3ab2e849854fea7f2f45/> apply indentation at the start of each line

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 day passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.18.1 ([`9d15aac`](https://github.com/Icemic/huozi-rs/commit/9d15aac7f057f1e21f68b0ea9a425f0ed1df0add))
    - Apply indentation at the start of each line ([`82225be`](https://github.com/Icemic/huozi-rs/commit/82225be772a05154d91e3ab2e849854fea7f2f45))
</details>

## v0.18.0 (2026-08-03)

<csr-id-22fd84f511ea23539204bc8031f8d462f195113c/>
<csr-id-a77f52ef8f7c18b7caa4f88cdb34958fed81e62d/>

### New Features

 - <csr-id-80871f156d1ca66b245d58f25a4d5890b17f5ce8/> add hanging punctuation tolerance control
 - <csr-id-c7b4c80f98763a6237733c66d87c339e93207165/> add hanging punctuation tolerance setting
 - <csr-id-dc76e7af836815ff423f0ead2f281ccbd1b5dc7b/> support optional box dimensions
 - <csr-id-c55239aff39148b562994cff2543544eef427592/> hang line-end punctuation with test
 - <csr-id-aca04131c4428ce36dd9ca730b253ae63b539974/> compress adjacent CJK punctuation
 - <csr-id-bc034893e48a08b40974056029c028ee3a1fd194/> add punctuation adjustment configuration

### Bug Fixes

 - <csr-id-80b80cb7b2c21ca70090b15bec6428ec7fe5ebab/> test

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 12 commits contributed to the release over the course of 8 calendar days.
 - 10 days passed between releases.
 - 9 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.18.0 ([`7d4ca41`](https://github.com/Icemic/huozi-rs/commit/7d4ca4135eb5653d15fcc12521354049ada62268))
    - Add hanging punctuation tolerance control ([`80871f1`](https://github.com/Icemic/huozi-rs/commit/80871f156d1ca66b245d58f25a4d5890b17f5ce8))
    - Test ([`80b80cb`](https://github.com/Icemic/huozi-rs/commit/80b80cb7b2c21ca70090b15bec6428ec7fe5ebab))
    - Merge branch 'DrCMWither/main' ([`ff06b73`](https://github.com/Icemic/huozi-rs/commit/ff06b736444c03d188b65941bd729508c4afcf4f))
    - Add hanging punctuation tolerance setting ([`c7b4c80`](https://github.com/Icemic/huozi-rs/commit/c7b4c80f98763a6237733c66d87c339e93207165))
    - Remove inline punctuation tests ([`a77f52e`](https://github.com/Icemic/huozi-rs/commit/a77f52ef8f7c18b7caa4f88cdb34958fed81e62d))
    - Support optional box dimensions ([`dc76e7a`](https://github.com/Icemic/huozi-rs/commit/dc76e7af836815ff423f0ead2f281ccbd1b5dc7b))
    - Expose debug controls ([`22fd84f`](https://github.com/Icemic/huozi-rs/commit/22fd84f511ea23539204bc8031f8d462f195113c))
    - Hang line-end punctuation with test ([`c55239a`](https://github.com/Icemic/huozi-rs/commit/c55239aff39148b562994cff2543544eef427592))
    - Compress adjacent CJK punctuation ([`aca0413`](https://github.com/Icemic/huozi-rs/commit/aca04131c4428ce36dd9ca730b253ae63b539974))
    - Add punctuation adjustment configuration ([`bc03489`](https://github.com/Icemic/huozi-rs/commit/bc034893e48a08b40974056029c028ee3a1fd194))
    - Merge https://github.com/Icemic/huozi-rs ([`16a9e08`](https://github.com/Icemic/huozi-rs/commit/16a9e086f1b61ee5b9ee4cfe79d3fbb86d277a5c))
</details>

## v0.17.1 (2026-07-24)

### New Features

 - <csr-id-11a2bbf686ee5912a5ef8853df2435dad55b769b/> add layout_plain method for direct layout of text segments

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 6 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.17.1 ([`5fb16cb`](https://github.com/Icemic/huozi-rs/commit/5fb16cbf7fecf3947e2172ec84a270c143e54434))
    - Add layout_plain method for direct layout of text segments ([`11a2bbf`](https://github.com/Icemic/huozi-rs/commit/11a2bbf686ee5912a5ef8853df2435dad55b769b))
</details>

## v0.17.0 (2026-07-18)

<csr-id-58b9c95ad99c83c91dab1a707fbfbc0870685307/>
<csr-id-5315c057b431498a9bbd6d2c061727539ffa91c5/>

### Bug Fixes

 - <csr-id-f37e8b70859a1bc27876113449b5ead2af2418a6/> improve IME cursor handling and optimize redraw logic
 - <csr-id-d011640855653aa90b345d1b6db2bfe6b53fb0bc/> add IME cursor area update for better text input handling

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 12 commits contributed to the release over the course of 121 calendar days.
 - 156 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.17.0 ([`f9fbfd8`](https://github.com/Icemic/huozi-rs/commit/f9fbfd8d5d268ec2efbb276a48ae14c8df167fee))
    - Update deps ([`58b9c95`](https://github.com/Icemic/huozi-rs/commit/58b9c95ad99c83c91dab1a707fbfbc0870685307))
    - Update egui and fix compatibility ([`5315c05`](https://github.com/Icemic/huozi-rs/commit/5315c057b431498a9bbd6d2c061727539ffa91c5))
    - Merge upstream ([`e7a623b`](https://github.com/Icemic/huozi-rs/commit/e7a623b19271babe6ae091e916785aede55bdd88))
    - Implement shorthand parsing for stroke and shadow styles ([`b15b48c`](https://github.com/Icemic/huozi-rs/commit/b15b48c92edd615546756a92bb3550c12df0dbba))
    - Feat(parser): implement stroke and shadow shorthand styles: implements `FromSt`r for `StrokeStyle` and `ShadowStyle`, enabling the existing [stroke=...] and [shadow=...] parser paths. ([`235c56e`](https://github.com/Icemic/huozi-rs/commit/235c56effe253d88ac8ccacbcd9eaa532b640417))
    - Implement shorthand parsing for stroke and shadow styles ([`427e4e6`](https://github.com/Icemic/huozi-rs/commit/427e4e68dc60b7d3dc47952b7b13b72fc2113663))
    - Feat(parser): implement stroke and shadow shorthand styles: implements `FromSt`r for `StrokeStyle` and `ShadowStyle`, enabling the existing [stroke=...] and [shadow=...] parser paths. ([`99f9fbb`](https://github.com/Icemic/huozi-rs/commit/99f9fbb3b96195e0469862539258af227c984575))
    - Improve IME cursor handling and optimize redraw logic ([`f37e8b7`](https://github.com/Icemic/huozi-rs/commit/f37e8b70859a1bc27876113449b5ead2af2418a6))
    - Add IME cursor area update for better text input handling ([`d011640`](https://github.com/Icemic/huozi-rs/commit/d011640855653aa90b345d1b6db2bfe6b53fb0bc))
    - Update rendering example for wgpu 29 and egui 0.34 ([`62cc6a1`](https://github.com/Icemic/huozi-rs/commit/62cc6a171238faf4310047ed56291be64da6e42b))
    - Update deps ([`b116025`](https://github.com/Icemic/huozi-rs/commit/b116025bf5cd992f3cf7d9ea4d652c547595c8b7))
</details>

## v0.16.3 (2026-02-12)

<csr-id-af28df86d478ec06dd30d64f631274848a5fd69a/>

### Bug Fixes

 - <csr-id-2c30899fdbe882c318ee02c8f5074047fb60b6ae/> pass input as &str to convert errors

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 54 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.16.3 ([`540bed7`](https://github.com/Icemic/huozi-rs/commit/540bed7cc3d3abfaa05f2285e359857ff293d431))
    - Pass input as &str to convert errors ([`2c30899`](https://github.com/Icemic/huozi-rs/commit/2c30899fdbe882c318ee02c8f5074047fb60b6ae))
    - Add test for parsing failure with invalid segment ([`af28df8`](https://github.com/Icemic/huozi-rs/commit/af28df86d478ec06dd30d64f631274848a5fd69a))
</details>

## v0.16.2 (2025-12-20)

### Bug Fixes

 - <csr-id-af2d0c093ed0de0603d930412e07d1c6a03df720/> correct total height calculation in layout

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 20 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.16.2 ([`a966862`](https://github.com/Icemic/huozi-rs/commit/a9668622a64a6d2a4da339d926e71adff25437a0))
    - Correct total height calculation in layout ([`af2d0c0`](https://github.com/Icemic/huozi-rs/commit/af2d0c093ed0de0603d930412e07d1c6a03df720))
</details>

## v0.16.1 (2025-11-30)

### Bug Fixes

 - <csr-id-ce7272abb41c020c527358084e47d4d9785c3e3f/> update Segment struct to use Cow for content

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 3 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.16.1 ([`7d7449a`](https://github.com/Icemic/huozi-rs/commit/7d7449a33d63b28b70034092c9031a56ccdfb5ab))
    - Update Segment struct to use Cow for content ([`ce7272a`](https://github.com/Icemic/huozi-rs/commit/ce7272abb41c020c527358084e47d4d9785c3e3f))
</details>

## v0.16.0 (2025-11-27)

<csr-id-a4c35e5639c3b8d87d4617916b35ce0403d2e92b/>
<csr-id-1bbcac6c85bf814198d59cff3d99c2f9ef8db8d4/>
<csr-id-f21e6a97b29ac15d24853278e5637ea7a7ad7a6a/>
<csr-id-1ddee733c18c58f8c9558aca8ced2c27b34fbe04/>
<csr-id-bea4470493a8db98199a1df962565306d34f5878/>
<csr-id-85f47eb5535b185247ad8dcb3e3477ea11f1c66d/>
<csr-id-2d9a7068dd0f8ca5d9b2d80984a3a30f27dbd6fe/>
<csr-id-e7d0fffa95f498e58cd0620dd903497466ffe24f/>
<csr-id-37d792a0b9521ccd7f2462e6b91f0ae832773579/>
<csr-id-197d43b3df4ee0c9ae2a3643341f8ce1b8e2c86e/>
<csr-id-ae1e3e4b3158272f68922ec3489a85bbeacb33db/>
<csr-id-d6bebc64fc340bcdbfcae7beee4db2b6b8c49213/>
<csr-id-54908a4a52b788c0a0c04a3a9d343d3d216eb1aa/>
<csr-id-2b06fba0ea7cdc56c842a0b517ae70041536e51e/>

### Documentation

 - <csr-id-0b482751f68e2ca5f2487028bf6e47d1d6cb886e/> update README files with English version and add GUI debugger image
 - <csr-id-6f64fdfbdc44423369dafae702299f7e075858a5/> add GUI debugging section with example usage

### New Features

 - <csr-id-5d24765a0c18844a3c13ddfbc15f72be19826c77/> add derive attributes for Segment struct
 - <csr-id-dc200ef1ee66be6f5a68729d08de5adcea97cc69/> add support for empty tags in tag parsing
 - <csr-id-b5ed301e57f0ba0d84f06fdcb8f4f3dc79c21ced/> add source range record for parser

### Bug Fixes

 - <csr-id-50320d6c7c10046168827cdc3a2a90ea8e6b6721/> update edition to 2024 in Cargo.toml
 - <csr-id-28303ad66689e01b4062d849f0758ce6d50f7ff9/> correct segment range start calculation and save last segment span in layout parsing
 - <csr-id-a88222e300c177b24dcf62b8d0f6c00e7f6fbe14/> transforming from element to text span
 - <csr-id-4047f4810ba447a48e41e8d4a6ab4ed317d93f6e/> correct spelling of TextRun in documentation examples
 - <csr-id-6b1868ff09798a5a5d01487ea827591807af299c/> test case
 - <csr-id-bdfd1434c48d7fd1675e2f2aa7caaaba08441b4b/> add LFS tracking for snapshot files

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 28 commits contributed to the release over the course of 19 calendar days.
 - 20 days passed between releases.
 - 25 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.16.0 ([`738c07f`](https://github.com/Icemic/huozi-rs/commit/738c07f4329423a86f456a284108f8513d504d32))
    - Update edition to 2024 in Cargo.toml ([`50320d6`](https://github.com/Icemic/huozi-rs/commit/50320d6c7c10046168827cdc3a2a90ea8e6b6721))
    - Update deps ([`2bed23a`](https://github.com/Icemic/huozi-rs/commit/2bed23a76d9c286d183f665ccaa2b1d9b81fe0fb))
    - Correct segment range start calculation and save last segment span in layout parsing ([`28303ad`](https://github.com/Icemic/huozi-rs/commit/28303ad66689e01b4062d849f0758ce6d50f7ff9))
    - Add derive attributes for Segment struct ([`5d24765`](https://github.com/Icemic/huozi-rs/commit/5d24765a0c18844a3c13ddfbc15f72be19826c77))
    - Update layout functions to include SegmentGlyphSpan for segment-based glyph management ([`a4c35e5`](https://github.com/Icemic/huozi-rs/commit/a4c35e5639c3b8d87d4617916b35ce0403d2e92b))
    - Add segment_id to Element and update related parsing logic ([`1bbcac6`](https://github.com/Icemic/huozi-rs/commit/1bbcac6c85bf814198d59cff3d99c2f9ef8db8d4))
    - Replace string parsing with segment-based parsing in layout and parser ([`f21e6a9`](https://github.com/Icemic/huozi-rs/commit/f21e6a97b29ac15d24853278e5637ea7a7ad7a6a))
    - Add documentation comments for text parsing and layout functions ([`1ddee73`](https://github.com/Icemic/huozi-rs/commit/1ddee733c18c58f8c9558aca8ced2c27b34fbe04))
    - Update SourceRange to use Option<SegmentId> and adjust TextRun to use SourceRange directly ([`bea4470`](https://github.com/Icemic/huozi-rs/commit/bea4470493a8db98199a1df962565306d34f5878))
    - Update test inputs to use bracketed syntax for elements ([`85f47eb`](https://github.com/Icemic/huozi-rs/commit/85f47eb5535b185247ad8dcb3e3477ea11f1c66d))
    - Move ColorSpace and get_color_value to a new color_space module ([`2d9a706`](https://github.com/Icemic/huozi-rs/commit/2d9a7068dd0f8ca5d9b2d80984a3a30f27dbd6fe))
    - Move SegmentId definition to segment module and update source_range to use it ([`e7d0fff`](https://github.com/Icemic/huozi-rs/commit/e7d0fffa95f498e58cd0620dd903497466ffe24f))
    - Move to_spans tests to mod file from separate test; set to_spans as crate public ([`37d792a`](https://github.com/Icemic/huozi-rs/commit/37d792a0b9521ccd7f2462e6b91f0ae832773579))
    - Remove parser feature condition ([`197d43b`](https://github.com/Icemic/huozi-rs/commit/197d43b3df4ee0c9ae2a3643341f8ce1b8e2c86e))
    - Split functionality into separate files ([`ae1e3e4`](https://github.com/Icemic/huozi-rs/commit/ae1e3e4b3158272f68922ec3489a85bbeacb33db))
    - Add tests for text parsing ([`2b06fba`](https://github.com/Icemic/huozi-rs/commit/2b06fba0ea7cdc56c842a0b517ae70041536e51e))
    - Change text parameter type from Vec<String> to &str in parsing functions ([`d6bebc6`](https://github.com/Icemic/huozi-rs/commit/d6bebc64fc340bcdbfcae7beee4db2b6b8c49213))
    - Transforming from element to text span ([`a88222e`](https://github.com/Icemic/huozi-rs/commit/a88222e300c177b24dcf62b8d0f6c00e7f6fbe14))
    - Correct spelling of TextRun in documentation examples ([`4047f48`](https://github.com/Icemic/huozi-rs/commit/4047f4810ba447a48e41e8d4a6ab4ed317d93f6e))
    - Add support for empty tags in tag parsing ([`dc200ef`](https://github.com/Icemic/huozi-rs/commit/dc200ef1ee66be6f5a68729d08de5adcea97cc69))
    - Test case ([`6b1868f`](https://github.com/Icemic/huozi-rs/commit/6b1868ff09798a5a5d01487ea827591807af299c))
    - Feat: implement source range tracking in text parsing and layout - add SourceRange and SegmentId structs for tracking source positions - modify TextRun to include source_range field - create TextSpan struct to group multiple TextRuns - update parse_text_recursive to utilize new structures for better text layout management ([`6714e85`](https://github.com/Icemic/huozi-rs/commit/6714e85f76fe0dfc8fc3f1111ba71ec4923c7fad))
    - Add source range record for parser ([`b5ed301`](https://github.com/Icemic/huozi-rs/commit/b5ed301e57f0ba0d84f06fdcb8f4f3dc79c21ced))
    - Rename TextSection to TextRun ([`54908a4`](https://github.com/Icemic/huozi-rs/commit/54908a4a52b788c0a0c04a3a9d343d3d216eb1aa))
    - Update README files with English version and add GUI debugger image ([`0b48275`](https://github.com/Icemic/huozi-rs/commit/0b482751f68e2ca5f2487028bf6e47d1d6cb886e))
    - Add LFS tracking for snapshot files ([`bdfd143`](https://github.com/Icemic/huozi-rs/commit/bdfd1434c48d7fd1675e2f2aa7caaaba08441b4b))
    - Add GUI debugging section with example usage ([`6f64fdf`](https://github.com/Icemic/huozi-rs/commit/6f64fdfbdc44423369dafae702299f7e075858a5))
</details>

## v0.15.0 (2025-11-07)

<csr-id-9965186256147e10fc87dca5d6e7413d8dc09fda/>
<csr-id-3840a9f0e3688793f43efbc9a5799c6de7b8696e/>
<csr-id-86852f5d2544aa149c4deff3ead411471b9f1aa1/>

### New Features

<csr-id-989391b96f1a3ded60e7f62a3c44b67344b1fe85/>

 - <csr-id-3226fe6180edbbad7d9db4e9980af8139bf0cdf4/> add fill_buffer to Vertex struct to support hollow text
 - <csr-id-c9d90b78d84afb43b152dcc1f41217b2c60a2a09/> move measuring and logging time taken to preload SDF texture characters to `texture` example
 - <csr-id-46f830c9c688e72ccd71fc2c9a14eff9b955b680/> add default text style, stroke, and shadow styles
 - <csr-id-b25bdc54f759db061e6d5640a7f442914eaa712f/> move egui ui to separate mod
 - <csr-id-ce41c680f598d908779cc5817e294ef645f4f608/> change default text and use custom color picker
 - <csr-id-178e6354952970fd2aedd34d178ad75809179e84/> Add custom color picker
 - <csr-id-c3a870ff25255aa4700206397f9106eec9038d98/> Simplify color editing for fill, stroke, and shadow colors in UI
 - <csr-id-d765518fc6ba3dd2ddb0af2660750e694e38c532/> Add Fira Code font support and adjust font priority settings
 - <csr-id-be9ca26d0ece4973e82a2957b77eb70a3635a89b/> Refactor font handling and integrate font selection in UI
 - <csr-id-36644158de40c5166f4a632425cddcd26b789e7a/> Add built-in font support with multiple font files
 - <csr-id-8cc2c04bc9e7698ccb1c6e3ea34e314fd2da25f3/> Enhance layout and text style configuration in egui integration
 - <csr-id-72ef1ebf29e8c24be353e5b2ae192b4edc6b8e0c/> Integrate egui for text input and rendering
   - Added egui and related dependencies to Cargo.toml.

### Bug Fixes

 - <csr-id-fd33c5e54e2ceee6bb4c3e1b2dafe5f2484c2c98/> remove debug print
 - <csr-id-de807c61dce04d7b64b668b183b90bf54359e062/> potential panic on SDF calculation
 - <csr-id-542f83e0ebaee8fe73cc58e94e10aaa081e79176/> prevent drawing with empty vertex buffer
 - <csr-id-62601dc8a54a3eb06426e9f9a79fafe39da5305a/> adjust fill_buffer logic to enable shadow drawing when fill alpha is not 0
 - <csr-id-c48c24221437747ecbef3cc962a977040577aba0/> increase shadow blur range from 50 to 100
 - <csr-id-aa81d3855edcf080f0f6c28e145541a18b9f5991/> ensure buffer value is non-negative before passing to shader
 - <csr-id-6c5499ae1bc75eb54ba1237476ed01c137422eb1/> update RADIUS constant from 16 to 24 for better stroke and shadow

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 26 commits contributed to the release over the course of 2 calendar days.
 - 4 days passed between releases.
 - 23 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.15.0 ([`302244c`](https://github.com/Icemic/huozi-rs/commit/302244c207473530071161d4fb747f5f33008b07))
    - Remove debug print ([`fd33c5e`](https://github.com/Icemic/huozi-rs/commit/fd33c5e54e2ceee6bb4c3e1b2dafe5f2484c2c98))
    - Add source han serif cn semibold ([`359d121`](https://github.com/Icemic/huozi-rs/commit/359d121a8c89eebe5a755fa6e7c04d5b4b771da9))
    - Potential panic on SDF calculation ([`de807c6`](https://github.com/Icemic/huozi-rs/commit/de807c61dce04d7b64b668b183b90bf54359e062))
    - Prevent drawing with empty vertex buffer ([`542f83e`](https://github.com/Icemic/huozi-rs/commit/542f83e0ebaee8fe73cc58e94e10aaa081e79176))
    - Update egui ui ([`9965186`](https://github.com/Icemic/huozi-rs/commit/9965186256147e10fc87dca5d6e7413d8dc09fda))
    - Adjust fill_buffer logic to enable shadow drawing when fill alpha is not 0 ([`62601dc`](https://github.com/Icemic/huozi-rs/commit/62601dc8a54a3eb06426e9f9a79fafe39da5305a))
    - Update LXGW WenKai Lite ([`200dc88`](https://github.com/Icemic/huozi-rs/commit/200dc88fe20c927d5dbcf0ac8c82e02b31d9ee2b))
    - Increase shadow blur range from 50 to 100 ([`c48c242`](https://github.com/Icemic/huozi-rs/commit/c48c24221437747ecbef3cc962a977040577aba0))
    - Add fill_buffer to Vertex struct to support hollow text ([`3226fe6`](https://github.com/Icemic/huozi-rs/commit/3226fe6180edbbad7d9db4e9980af8139bf0cdf4))
    - Move measuring and logging time taken to preload SDF texture characters to `texture` example ([`c9d90b7`](https://github.com/Icemic/huozi-rs/commit/c9d90b78d84afb43b152dcc1f41217b2c60a2a09))
    - Add grid_count to Glyph struct and adjust layout calculations for glyph rendering ([`3840a9f`](https://github.com/Icemic/huozi-rs/commit/3840a9f0e3688793f43efbc9a5799c6de7b8696e))
    - Ensure buffer value is non-negative before passing to shader ([`aa81d38`](https://github.com/Icemic/huozi-rs/commit/aa81d3855edcf080f0f6c28e145541a18b9f5991))
    - Update RADIUS constant from 16 to 24 for better stroke and shadow ([`6c5499a`](https://github.com/Icemic/huozi-rs/commit/6c5499ae1bc75eb54ba1237476ed01c137422eb1))
    - Add default text style, stroke, and shadow styles ([`46f830c`](https://github.com/Icemic/huozi-rs/commit/46f830c9c688e72ccd71fc2c9a14eff9b955b680))
    - Move egui ui to separate mod ([`b25bdc5`](https://github.com/Icemic/huozi-rs/commit/b25bdc54f759db061e6d5640a7f442914eaa712f))
    - Change default text and use custom color picker ([`ce41c68`](https://github.com/Icemic/huozi-rs/commit/ce41c680f598d908779cc5817e294ef645f4f608))
    - Add custom color picker ([`178e635`](https://github.com/Icemic/huozi-rs/commit/178e6354952970fd2aedd34d178ad75809179e84))
    - Remove last_rendered_text field and simplify text rendering logic ([`86852f5`](https://github.com/Icemic/huozi-rs/commit/86852f5d2544aa149c4deff3ead411471b9f1aa1))
    - Simplify color editing for fill, stroke, and shadow colors in UI ([`c3a870f`](https://github.com/Icemic/huozi-rs/commit/c3a870ff25255aa4700206397f9106eec9038d98))
    - Add Fira Code font support and adjust font priority settings ([`d765518`](https://github.com/Icemic/huozi-rs/commit/d765518fc6ba3dd2ddb0af2660750e694e38c532))
    - Refactor font handling and integrate font selection in UI ([`be9ca26`](https://github.com/Icemic/huozi-rs/commit/be9ca26d0ece4973e82a2957b77eb70a3635a89b))
    - Add built-in font support with multiple font files ([`3664415`](https://github.com/Icemic/huozi-rs/commit/36644158de40c5166f4a632425cddcd26b789e7a))
    - Enhance layout and text style configuration in egui integration ([`8cc2c04`](https://github.com/Icemic/huozi-rs/commit/8cc2c04bc9e7698ccb1c6e3ea34e314fd2da25f3))
    - Integrate egui for text input and rendering ([`72ef1eb`](https://github.com/Icemic/huozi-rs/commit/72ef1ebf29e8c24be353e5b2ae192b4edc6b8e0c))
    - Upgrade to winit 0.30.x ([`989391b`](https://github.com/Icemic/huozi-rs/commit/989391b96f1a3ded60e7f62a3c44b67344b1fe85))
</details>

## v0.14.3 (2025-11-03)

<csr-id-1ee6e7dc00a8edb67031b8d464219bf4bba2dfb7/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 day passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.14.3 ([`3c16ca5`](https://github.com/Icemic/huozi-rs/commit/3c16ca5c5bf86645f01dc2794cd9465698a4e917))
    - Remove png feature of `image` crate in deps ([`1ee6e7d`](https://github.com/Icemic/huozi-rs/commit/1ee6e7dc00a8edb67031b8d464219bf4bba2dfb7))
</details>

## v0.14.2 (2025-11-02)

### New Features

 - <csr-id-a6079bebedb291c9973f9e509a5698d332bec0bd/> add scale_ratio field to GlyphVertices struct
 - <csr-id-803341a534f4b6b38f9d32265aa75289ff6cc756/> add PartialEq and Eq traits to LayoutDirection enum

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 4 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.14.2 ([`9b7bfd8`](https://github.com/Icemic/huozi-rs/commit/9b7bfd8b6d0dd194b2b36ebcd7afdf0c5c17b30f))
    - Add scale_ratio field to GlyphVertices struct ([`a6079be`](https://github.com/Icemic/huozi-rs/commit/a6079bebedb291c9973f9e509a5698d332bec0bd))
    - Add PartialEq and Eq traits to LayoutDirection enum ([`803341a`](https://github.com/Icemic/huozi-rs/commit/803341a534f4b6b38f9d32265aa75289ff6cc756))
</details>

## v0.14.1 (2025-10-29)

### New Features

 - <csr-id-87af5bdc34a9ac11daf4cdf0fba0b21838743d11/> add support for custom parsing with parse_with function

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.14.1 ([`854a719`](https://github.com/Icemic/huozi-rs/commit/854a719135737932a7b9141c26daff2b0b392769))
    - Add support for custom parsing with parse_with function ([`87af5bd`](https://github.com/Icemic/huozi-rs/commit/87af5bdc34a9ac11daf4cdf0fba0b21838743d11))
</details>

## v0.14.0 (2025-10-29)

### Documentation

 - <csr-id-0818a3fae18c1bea95808b7d8397b64422cd4805/> add docs for text tag syntax

### New Features

 - <csr-id-61b24ec98b9b5df50353b58c89e98fc61152cb2c/> add integration tests for custom tag symbols with Unicode support
 - <csr-id-97aebc3f2a868a70f447900578515b51f3552809/> implement customizable tag symbols for parsing
 - <csr-id-1fde2ecdb8da69f334a45fb1f6e3f122941c6d83/> add support for single-quoted strings in parser
 - <csr-id-fe9acdeac3799a0368d5ac77c7bfe9b76e78af59/> remove escaped transform while support [] escape as an exception

### Bug Fixes

 - <csr-id-e3a6fba0c4f4e229a9912cf6c2c92086861fd7be/> update ParseResult type annotations

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 7 commits contributed to the release over the course of 1 calendar day.
 - 21 days passed between releases.
 - 6 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.14.0 ([`1df9b03`](https://github.com/Icemic/huozi-rs/commit/1df9b037f5b9d97560878a7b0cb0b6c79e6cedea))
    - Add docs for text tag syntax ([`0818a3f`](https://github.com/Icemic/huozi-rs/commit/0818a3fae18c1bea95808b7d8397b64422cd4805))
    - Add integration tests for custom tag symbols with Unicode support ([`61b24ec`](https://github.com/Icemic/huozi-rs/commit/61b24ec98b9b5df50353b58c89e98fc61152cb2c))
    - Implement customizable tag symbols for parsing ([`97aebc3`](https://github.com/Icemic/huozi-rs/commit/97aebc3f2a868a70f447900578515b51f3552809))
    - Add support for single-quoted strings in parser ([`1fde2ec`](https://github.com/Icemic/huozi-rs/commit/1fde2ecdb8da69f334a45fb1f6e3f122941c6d83))
    - Remove escaped transform while support [] escape as an exception ([`fe9acde`](https://github.com/Icemic/huozi-rs/commit/fe9acdeac3799a0368d5ac77c7bfe9b76e78af59))
    - Update ParseResult type annotations ([`e3a6fba`](https://github.com/Icemic/huozi-rs/commit/e3a6fba0c4f4e229a9912cf6c2c92086861fd7be))
</details>

## v0.13.0 (2025-10-08)

### New Features

 - <csr-id-c6ca983b2bf1313a56278ec6df409509b1e7cd6a/> update wgpu version to 27.0

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 18 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.13.0 ([`944ff2d`](https://github.com/Icemic/huozi-rs/commit/944ff2d2594490bd86fe32cad437d2da6a9b4dee))
    - Update wgpu version to 27.0 ([`c6ca983`](https://github.com/Icemic/huozi-rs/commit/c6ca983b2bf1313a56278ec6df409509b1e7cd6a))
</details>

## v0.12.0 (2025-09-20)

### New Features

 - <csr-id-bfa5c27f5499720d0c6ebbb530b2879223373741/> bump wgpu to ^26.0

### Bug Fixes

 - <csr-id-afee0947cfb41438b3a15b67bd3df97b78c9ca97/> update deps

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 7 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.12.0 ([`b531fd9`](https://github.com/Icemic/huozi-rs/commit/b531fd96e2b660800c88f45fe1988438fcdd825c))
    - Update deps ([`afee094`](https://github.com/Icemic/huozi-rs/commit/afee0947cfb41438b3a15b67bd3df97b78c9ca97))
    - Bump wgpu to ^26.0 ([`bfa5c27`](https://github.com/Icemic/huozi-rs/commit/bfa5c27f5499720d0c6ebbb530b2879223373741))
</details>

## v0.11.0 (2025-09-13)

<csr-id-fe08e4fecbabe57da06876fbad36aa2526279a08/>
<csr-id-55800ade7b9b1f52d35a90c33d3e739edcd09484/>
<csr-id-ef2edac8d0cbb517d709bdfc706573172dd50950/>
<csr-id-3c77fa16189fd7237c3dc50d684e0c6c76391492/>

### New Features

<csr-id-a75e83cf1f9ea836164791d7218c2b25c2de9822/>

 - <csr-id-89285ec6723e726a796bd449cffbac4a74c6c903/> add text shaping and font analysis tools
   Adds rustybuzz and ttf-parser dependencies to enable advanced text shaping and font metrics analysis.
   
   Includes two new example programs:
   - buzz_info: demonstrates text shaping with language support and OpenType features

### Bug Fixes

 - <csr-id-1942b9608b424de1b88712e177ecbbe4fa31f34f/> adjust stroke and shadow calculations for consistent scaling
 - <csr-id-dc9525021521ef5cbb9d9b16bc6d6165b3c6299b/> apply consistent scaling to both x and y axes
 - <csr-id-aa3595d150e1e3184517e1a034a78f21216d63d1/> update ab_glyph version and adjust default features in Cargo.toml

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 10 commits contributed to the release over the course of 45 calendar days.
 - 47 days passed between releases.
 - 9 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.11.0 ([`9e516aa`](https://github.com/Icemic/huozi-rs/commit/9e516aa37ba80022e092a79383038d10f83e7612))
    - Add text shaping and font analysis tools ([`89285ec`](https://github.com/Icemic/huozi-rs/commit/89285ec6723e726a796bd449cffbac4a74c6c903))
    - Adjust stroke and shadow calculations for consistent scaling ([`1942b96`](https://github.com/Icemic/huozi-rs/commit/1942b9608b424de1b88712e177ecbbe4fa31f34f))
    - Apply consistent scaling to both x and y axes ([`dc95250`](https://github.com/Icemic/huozi-rs/commit/dc9525021521ef5cbb9d9b16bc6d6165b3c6299b))
    - Update roadmap ([`fe08e4f`](https://github.com/Icemic/huozi-rs/commit/fe08e4fecbabe57da06876fbad36aa2526279a08))
    - Add FiraCode font files and license ([`a75e83c`](https://github.com/Icemic/huozi-rs/commit/a75e83cf1f9ea836164791d7218c2b25c2de9822))
    - Remove rusttype.rs ([`55800ad`](https://github.com/Icemic/huozi-rs/commit/55800ade7b9b1f52d35a90c33d3e739edcd09484))
    - Optimizes performance ([`ef2edac`](https://github.com/Icemic/huozi-rs/commit/ef2edac8d0cbb517d709bdfc706573172dd50950))
    - Update ab_glyph version and adjust default features in Cargo.toml ([`aa3595d`](https://github.com/Icemic/huozi-rs/commit/aa3595d150e1e3184517e1a034a78f21216d63d1))
    - Remove unused code and example function ([`3c77fa1`](https://github.com/Icemic/huozi-rs/commit/3c77fa16189fd7237c3dc50d684e0c6c76391492))
</details>

## v0.10.0 (2025-07-28)

### Bug Fixes

 - <csr-id-684038e0fc151c3dc83800ebeefcefd747f6cf2b/> implement Send and Sync traits for Huozi struct when font_kit feature is enabled
 - <csr-id-37e35c1c9c09efdb0d1f8c85a8f03b7ccdcc6d41/> revert changes on sdf calculation
 - <csr-id-6f7e92bb82be3d685149d34fc8056862c50be8fe/> optimize glyph rasterization and metrics calculation in font_kit
 - <csr-id-ffd6f2da732add785f4131b33bda177215d520c1/> update hinting options to None for improved glyph rendering
 - <csr-id-48936b30fb371ba7283afe0dae5d6906e8a9aae3/> improve SDF alpha handling and prevent interpolation artifacts
 - <csr-id-8e5a5d2e84c81a0933950d7a08cfe5f30987cc88/> Corrects buffer values for different color spaces
   Adjusts buffer calculations to account for gamma correction differences between Linear and SRGB color spaces.
   
   Uses theoretically precise conversion values (Linear 0.5 = SRGB 0.735357) for fill rendering and maintains original empirically tuned values for stroke and shadow effects.
   
   Uncomments gamma calculation to enable proper anti-aliasing support.
 - <csr-id-375ed182547af5cb1307b2164f229675961c8a52/> Correct glyph scaling and rendering parameters for font-kit backend

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 8 commits contributed to the release.
 - 18 days passed between releases.
 - 7 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.10.0 ([`5902e4a`](https://github.com/Icemic/huozi-rs/commit/5902e4ae6e24d0d810009fc80e46b0305d30676b))
    - Implement Send and Sync traits for Huozi struct when font_kit feature is enabled ([`684038e`](https://github.com/Icemic/huozi-rs/commit/684038e0fc151c3dc83800ebeefcefd747f6cf2b))
    - Revert changes on sdf calculation ([`37e35c1`](https://github.com/Icemic/huozi-rs/commit/37e35c1c9c09efdb0d1f8c85a8f03b7ccdcc6d41))
    - Optimize glyph rasterization and metrics calculation in font_kit ([`6f7e92b`](https://github.com/Icemic/huozi-rs/commit/6f7e92bb82be3d685149d34fc8056862c50be8fe))
    - Update hinting options to None for improved glyph rendering ([`ffd6f2d`](https://github.com/Icemic/huozi-rs/commit/ffd6f2da732add785f4131b33bda177215d520c1))
    - Improve SDF alpha handling and prevent interpolation artifacts ([`48936b3`](https://github.com/Icemic/huozi-rs/commit/48936b30fb371ba7283afe0dae5d6906e8a9aae3))
    - Corrects buffer values for different color spaces ([`8e5a5d2`](https://github.com/Icemic/huozi-rs/commit/8e5a5d2e84c81a0933950d7a08cfe5f30987cc88))
    - Correct glyph scaling and rendering parameters for font-kit backend ([`375ed18`](https://github.com/Icemic/huozi-rs/commit/375ed182547af5cb1307b2164f229675961c8a52))
</details>

## v0.9.0 (2025-07-10)

<csr-id-30933fff198c564bac4da833839befb450d2758d/>
<csr-id-9273541ecd536ce9df96609fc47cf7025cbb56e3/>
<csr-id-b71b1d09d23621da8c62398fd0b293d5b151ef79/>

### New Features

 - <csr-id-4e64b5616c5fb7948439d82b738d341e9a37173b/> upgrade nom parser to v8.0
 - <csr-id-5ba9198a5b37043a9e905f5a2d14885687bd8bf1/> upgrade dependencies and simplify color handling
   Updates csscolorparser to v0.7, lru to v0.16, pollster to v0.4, and android_logger to v0.15.
   
   Removes custom color extension trait by leveraging built-in methods from the updated csscolorparser library, reducing code complexity and maintenance overhead.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release.
 - 203 days passed between releases.
 - 5 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi v0.9.0 ([`96cfc4d`](https://github.com/Icemic/huozi-rs/commit/96cfc4dff6f9df129925cef30f9142b040bb0794))
    - Add comprehensive changelog documentation ([`b71b1d0`](https://github.com/Icemic/huozi-rs/commit/b71b1d09d23621da8c62398fd0b293d5b151ef79))
    - Add TsangerYuYang font assets with LFS support ([`30933ff`](https://github.com/Icemic/huozi-rs/commit/30933fff198c564bac4da833839befb450d2758d))
    - Remove unused variables and update comment format ([`9273541`](https://github.com/Icemic/huozi-rs/commit/9273541ecd536ce9df96609fc47cf7025cbb56e3))
    - Upgrade nom parser to v8.0 ([`4e64b56`](https://github.com/Icemic/huozi-rs/commit/4e64b5616c5fb7948439d82b738d341e9a37173b))
    - Upgrade dependencies and simplify color handling ([`5ba9198`](https://github.com/Icemic/huozi-rs/commit/5ba9198a5b37043a9e905f5a2d14885687bd8bf1))
</details>

## v0.8.0 (2024-12-19)

<csr-id-849d16cdb1a250ed5219747d3d6e02450089a6ec/>

### New Features

 - <csr-id-198e61774fd02000c8bef3b3c47ffa9de5c9ae8d/> update constants for grid size, font size, buffer, and ascent to enlarge texture size for a single glyph from 48x48 to 96x96 for a better rendering appearance
 - <csr-id-accb24c53e37701df8c3d9972399cbe1be37769a/> add experimental font-kit support

### Bug Fixes

 - <csr-id-19c7aa712645afe74fd28f34489741d4d4283b28/> handle overwriting of texture blocks for expired glyphs
 - <csr-id-fa658767d207165835a9086d2822fc81b66c537b/> update font file path in texture example

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 144 calendar days.
 - 144 days passed between releases.
 - 5 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.8.0 ([`849d16c`](https://github.com/Icemic/huozi-rs/commit/849d16cdb1a250ed5219747d3d6e02450089a6ec))
    - Update constants for grid size, font size, buffer, and ascent to enlarge texture size for a single glyph from 48x48 to 96x96 for a better rendering appearance ([`198e617`](https://github.com/Icemic/huozi-rs/commit/198e61774fd02000c8bef3b3c47ffa9de5c9ae8d))
    - Handle overwriting of texture blocks for expired glyphs ([`19c7aa7`](https://github.com/Icemic/huozi-rs/commit/19c7aa712645afe74fd28f34489741d4d4283b28))
    - Update font file path in texture example ([`fa65876`](https://github.com/Icemic/huozi-rs/commit/fa658767d207165835a9086d2822fc81b66c537b))
    - Add experimental font-kit support ([`accb24c`](https://github.com/Icemic/huozi-rs/commit/accb24c53e37701df8c3d9972399cbe1be37769a))
    - Update readme ([`413a5a6`](https://github.com/Icemic/huozi-rs/commit/413a5a6b1a2f8cbbe8c830395fb0ca24bbb90493))
</details>

## v0.7.0 (2024-07-28)

<csr-id-f3fb438776f557ca5bc61f9181206cb954f4b01e/>
<csr-id-79a67baaaa980e7a1edc405e9625a56f496c0241/>
<csr-id-70abde19be0a2e134c702fbe908816814f30574f/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release over the course of 20 calendar days.
 - 21 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.7.0 ([`f3fb438`](https://github.com/Icemic/huozi-rs/commit/f3fb438776f557ca5bc61f9181206cb954f4b01e))
    - Bump wgpu to 22.0.0 ([`7a239aa`](https://github.com/Icemic/huozi-rs/commit/7a239aa679c3ef2f3de5234cafbc166d873f5508))
    - Fix Cargo.toml ([`79a67ba`](https://github.com/Icemic/huozi-rs/commit/79a67baaaa980e7a1edc405e9625a56f496c0241))
    - Feat: support generate vertices of sRGB color; fix: adapts example to use sRGB color; ([`2b35eb4`](https://github.com/Icemic/huozi-rs/commit/2b35eb4099133300074a1c389216e981d6929d33))
    - Update example for android compatibility ([`70abde1`](https://github.com/Icemic/huozi-rs/commit/70abde19be0a2e134c702fbe908816814f30574f))
</details>

## v0.6.0 (2024-07-07)

<csr-id-8139e3141b3010d21b8b9ecc3bd2172a1e918e84/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 124 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.6.0 ([`8139e31`](https://github.com/Icemic/huozi-rs/commit/8139e3141b3010d21b8b9ecc3bd2172a1e918e84))
    - Upgrade wgpu to 0.20; Upgrade fontdue to 0.9 ([`525a4f2`](https://github.com/Icemic/huozi-rs/commit/525a4f26e6457aaee6cf50585d61216971b7945b))
</details>

## v0.5.2 (2024-03-05)

<csr-id-c323551fa196476244e77e43fbf3f9c56aeec3ee/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 2 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.5.2 ([`c323551`](https://github.com/Icemic/huozi-rs/commit/c323551fa196476244e77e43fbf3f9c56aeec3ee))
    - Add Debug and Clone derive to GlyphVertices struct ([`b28d374`](https://github.com/Icemic/huozi-rs/commit/b28d374671c3c51c9398458586a3069ef12c5a26))
</details>

## v0.5.1 (2024-03-03)

<csr-id-3914f70736992f3ce6d19b31bdfbbf4e78d4f403/>
<csr-id-29276b37326ff7694471bbe938f1001edc4fede3/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release.
 - 21 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.5.1 ([`3914f70`](https://github.com/Icemic/huozi-rs/commit/3914f70736992f3ce6d19b31bdfbbf4e78d4f403))
    - Release huozi version 0.5.0 ([`29276b3`](https://github.com/Icemic/huozi-rs/commit/29276b37326ff7694471bbe938f1001edc4fede3))
    - Add `GlyphVertices` struct, providing glyph position infomation for rendering ([`dfb91c2`](https://github.com/Icemic/huozi-rs/commit/dfb91c2d30f8e47a7a45f789262b8e764f85e0d3))
    - Fix export name conflict ([`7c8db4b`](https://github.com/Icemic/huozi-rs/commit/7c8db4b4d7f7d286e332ce9c125e79097be66473))
</details>

## v0.4.2 (2024-02-11)

<csr-id-466c0a75c8cc2de5eb65f2525b6b9e17624b3dcc/>

### New Features

 - <csr-id-109604f68f8400e2d6c2d39c7ed5b9de07fc74c6/> Add image version tracking to the cache

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 day passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.4.2 ([`466c0a7`](https://github.com/Icemic/huozi-rs/commit/466c0a75c8cc2de5eb65f2525b6b9e17624b3dcc))
    - Add image version tracking to the cache ([`109604f`](https://github.com/Icemic/huozi-rs/commit/109604f68f8400e2d6c2d39c7ed5b9de07fc74c6))
</details>

## v0.4.1 (2024-02-10)

<csr-id-9611f3a97ef85dfedc773199363f652647b83a73/>
<csr-id-10c52143972473b87f05dd50e8d966a2b9a3e5c1/>
<csr-id-8c89261042bd9d74297a1af623a19f327594a698/>
<csr-id-0846e566036bf908fa5a959ed4d2be4786df5443/>
<csr-id-cf73c122bd0ad34d9495ccb39bf05cc15b4b3a4e/>
<csr-id-f4eda510ecba5c0a56c4006798ba3b6021005fb0/>
<csr-id-760bfea80da5cc408f5b083550512ffd2bf30d5a/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release over the course of 6 calendar days.
 - 8 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.4.1 ([`9611f3a`](https://github.com/Icemic/huozi-rs/commit/9611f3a97ef85dfedc773199363f652647b83a73))
    - Fix text layouting that calculates total width and height wrongly when text is single line ([`1539cbf`](https://github.com/Icemic/huozi-rs/commit/1539cbfdb6ba589e170e935f91ef901de0c424bd))
    - Add readme and license file ([`b4d8b64`](https://github.com/Icemic/huozi-rs/commit/b4d8b64450fc8c889f7364c70e8aa50654da32fa))
</details>

## v0.4.0 (2024-02-02)

<csr-id-8c89261042bd9d74297a1af623a19f327594a698/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 49 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.4.0 ([`8c89261`](https://github.com/Icemic/huozi-rs/commit/8c89261042bd9d74297a1af623a19f327594a698))
    - Upgrade wgpu to 0.19.1 and winit to 0.29.10 ([`539e39c`](https://github.com/Icemic/huozi-rs/commit/539e39c5275e2494ac414a4b1a2e03e7e0db791f))
</details>

## v0.3.0 (2023-12-15)

<csr-id-0846e566036bf908fa5a959ed4d2be4786df5443/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 113 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.3.0 ([`0846e56`](https://github.com/Icemic/huozi-rs/commit/0846e566036bf908fa5a959ed4d2be4786df5443))
    - Update dependencies and fix window size ([`5e38ef8`](https://github.com/Icemic/huozi-rs/commit/5e38ef8415e2393439699609b18d4380504a507d))
</details>

## v0.2.0 (2023-08-24)

<csr-id-cf73c122bd0ad34d9495ccb39bf05cc15b4b3a4e/>

### New Features

 - <csr-id-3dc0732bbe0d367aac698d71e2e189bea831b684/> bump all deps' version

### Bug Fixes

 - <csr-id-f7f3ed1d68f149118026ef5e5834b111839153d8/> coordinate calculation
 - <csr-id-3904d319a31bdf01c2c6050477f984728300cc72/> lint
 - <csr-id-d3367a0f61bdc872710aca0ee75985e014358372/> switch to use stable toolchain

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 7 calendar days.
 - 116 days passed between releases.
 - 5 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release huozi version 0.2.0 ([`cf73c12`](https://github.com/Icemic/huozi-rs/commit/cf73c122bd0ad34d9495ccb39bf05cc15b4b3a4e))
    - Coordinate calculation ([`f7f3ed1`](https://github.com/Icemic/huozi-rs/commit/f7f3ed1d68f149118026ef5e5834b111839153d8))
    - Update ([`900a869`](https://github.com/Icemic/huozi-rs/commit/900a869b729ae3bad81dff74b2ad8baba51e3fe3))
    - Lint ([`3904d31`](https://github.com/Icemic/huozi-rs/commit/3904d319a31bdf01c2c6050477f984728300cc72))
    - Bump all deps' version ([`3dc0732`](https://github.com/Icemic/huozi-rs/commit/3dc0732bbe0d367aac698d71e2e189bea831b684))
    - Switch to use stable toolchain ([`d3367a0`](https://github.com/Icemic/huozi-rs/commit/d3367a0f61bdc872710aca0ee75985e014358372))
</details>

## v0.1.0 (2023-04-30)

<csr-id-f4eda510ecba5c0a56c4006798ba3b6021005fb0/>
<csr-id-760bfea80da5cc408f5b083550512ffd2bf30d5a/>
<csr-id-10c52143972473b87f05dd50e8d966a2b9a3e5c1/>

### New Features

 - <csr-id-937c6f5c798b709f84e0f4e53e5ca83522db0054/> use open source fonts as samples
 - <csr-id-e00d96b5bfc72696d8d5fc33f9c47c1522794ca1/> huozi add parse api
 - <csr-id-6ae68e7c622ca8b57384912d1c71c3bb18dbe044/> adjust parse return value
 - <csr-id-9ba08faca72090b1a79cf614a72c4e4ca90ff3db/> move parser tests to mod
 - <csr-id-a5ddb201b3f387f503102a571aed6a4d907c7465/> parser
 - <csr-id-d7b3239421213b6312b31940bb0cd20608e9fb2c/> move layout func to Huozi impl
 - <csr-id-15d65f1df63693709a76d86d22dba99d81727211/> warn if glyph not exists
 - <csr-id-4645e32f18284fc12ac3cc2e1ae27a3cc07a93c6/> properly handles characters larger than 1em in width
 - <csr-id-5fb4c2f4453a9a166c376a5e39e23df0e0b2b16f/> make `wgpu` optional
 - <csr-id-e48cda3a49bfa22587cbe1a5cc16236057d4f54c/> better texture generation example
 - <csr-id-6ca41fc8a66aab188480365671e60afc15a636e3/> implement color to [f32;4] with trait
 - <csr-id-b204ed93a6c9630469e1a56e19c4844fdde826f8/> support stroke and shadow
 - <csr-id-d3057d794ca712edb51a24da58ee3d9466de4e87/> add layouting time log
 - <csr-id-3e69da196173c1439183432b4deb0a434240da19/> move color and buffer to vertex attribute
 - <csr-id-810413de40e7129c2fe65127c69b8f029f7ff204/> add features
 - <csr-id-f3418f8fa02b8920a8bd0d71b11fea713d227571/> switch font extractor via features
 - <csr-id-9a54ad624b028ea8880092da883433ed775c6b39/> font extractor, ab_glyph implement
 - <csr-id-1d490c64ca5ba4cc9cc035bc168b2434ac21d128/> better texture vertex calculation with font size
 - <csr-id-94d51a074b56cc8b6235e21a3a964c88b6d7eb1c/> log font load time and sdf texture gen time
 - <csr-id-8e935ea48ce1f8aa8e3232e84a32392e0cbd28d9/> basic layout
 - <csr-id-87723c4bb9866edf7dc3f5e1149d363a17f4357a/> tidy up codebase
 - <csr-id-9d8b9dcdd83c18efc073ebb9b13de5cc1e8ef58b/> cache sdf glyph with lru
 - <csr-id-58dbfc96fab5c5109528d0088168d6a0db27a90b/> render example
 - <csr-id-26008f4df915ce48b26ad783bf52935a85b9d47e/> sdf texture gen

### Bug Fixes

 - <csr-id-0042f6658a483e9343fa5a2cf2dda898a1d7e411/> adjust default values
 - <csr-id-1eba8f7e9826721361e2536143d28ced10941e33/> bump versions
 - <csr-id-f8ac1f4c300525122c08d125587fbb43a195f88b/> assets
 - <csr-id-053003defdb84833d1e2d735bf2c7ccecfbe6fba/> remove fonts with copyright problem
 - <csr-id-ba851f0b0bb54412ad4b85ea52ee72ee51744aab/> context name
 - <csr-id-bdf4ac1da381962f4ce04372d3d60dd84af23978/> remove useless EOF check
 - <csr-id-8331ecd3b3a60c3b9e070e643efedd38a8c58ec7/> lint
 - <csr-id-4e1fd9161a3572585fec8dafc61323d697864fbc/> texture gen example
 - <csr-id-c34827e2ad9d4559a483f999aeb50033745e1706/> shader buffer size
 - <csr-id-a06bd725395b60b12fb3896c19a12ad4795b8194/> critical bug causes render wrong
 - <csr-id-9061e7abae2679bdd1e2dcd8e6888d05cdba4e5f/> texture use constant as size
 - <csr-id-051dd8007fd59fd28704d20418ef86370709c076/> use fake INFINITY in edt algorithm
 - <csr-id-e9c7dbc88dafdbe688ef72dd85e35e6fc17b3d3f/> shader
 - <csr-id-b719c0b7b3aee04ff1e1800bfb9f1c90562da3d3/> gamma value
 - <csr-id-3b91363e38f6e9a00ec1c48ccd50cd6be8c36c62/> handling \n and \r
 - <csr-id-f80b686181658a29694b0b050fb3c64ff5b8ccdb/> sdf generation params
 - <csr-id-1dcfcbd5b64dae8f5d416cd734a2fb52b725c2f2/> remove `page` in uniforms
 - <csr-id-33265928eb2547fc5f0890b05259c4cf4bbb8744/> wired border around rendered glyph
 - <csr-id-5691faf1cff2a3a2ad9d6815ead206a1f0bf6fff/> texture format
 - <csr-id-e4dcdfd72639186ca0a22b4131ae9b25eaa414bc/> tidy up

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 51 commits contributed to the release over the course of 208 calendar days.
 - 47 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Add ignore files in package ([`f4eda51`](https://github.com/Icemic/huozi-rs/commit/f4eda510ecba5c0a56c4006798ba3b6021005fb0))
    - Add package metadata ([`760bfea`](https://github.com/Icemic/huozi-rs/commit/760bfea80da5cc408f5b083550512ffd2bf30d5a))
    - Adjust default values ([`0042f66`](https://github.com/Icemic/huozi-rs/commit/0042f6658a483e9343fa5a2cf2dda898a1d7e411))
    - Bump versions ([`1eba8f7`](https://github.com/Icemic/huozi-rs/commit/1eba8f7e9826721361e2536143d28ced10941e33))
    - Assets ([`f8ac1f4`](https://github.com/Icemic/huozi-rs/commit/f8ac1f4c300525122c08d125587fbb43a195f88b))
    - Move font assets into examples/ ([`10c5214`](https://github.com/Icemic/huozi-rs/commit/10c52143972473b87f05dd50e8d966a2b9a3e5c1))
    - Remove fonts with copyright problem ([`053003d`](https://github.com/Icemic/huozi-rs/commit/053003defdb84833d1e2d735bf2c7ccecfbe6fba))
    - Use open source fonts as samples ([`937c6f5`](https://github.com/Icemic/huozi-rs/commit/937c6f5c798b709f84e0f4e53e5ca83522db0054))
    - Feat: parse to String instead of &str fix: unescape ([`8c527cb`](https://github.com/Icemic/huozi-rs/commit/8c527cbbb6d1a74a036d1ac283ce115390ea9c1b))
    - Huozi add parse api ([`e00d96b`](https://github.com/Icemic/huozi-rs/commit/e00d96b5bfc72696d8d5fc33f9c47c1522794ca1))
    - Adjust parse return value ([`6ae68e7`](https://github.com/Icemic/huozi-rs/commit/6ae68e7c622ca8b57384912d1c71c3bb18dbe044))
    - Context name ([`ba851f0`](https://github.com/Icemic/huozi-rs/commit/ba851f0b0bb54412ad4b85ea52ee72ee51744aab))
    - Remove useless EOF check ([`bdf4ac1`](https://github.com/Icemic/huozi-rs/commit/bdf4ac1da381962f4ce04372d3d60dd84af23978))
    - Move parser tests to mod ([`9ba08fa`](https://github.com/Icemic/huozi-rs/commit/9ba08faca72090b1a79cf614a72c4e4ca90ff3db))
    - Parser ([`a5ddb20`](https://github.com/Icemic/huozi-rs/commit/a5ddb201b3f387f503102a571aed6a4d907c7465))
    - Move layout func to Huozi impl ([`d7b3239`](https://github.com/Icemic/huozi-rs/commit/d7b3239421213b6312b31940bb0cd20608e9fb2c))
    - Lint ([`8331ecd`](https://github.com/Icemic/huozi-rs/commit/8331ecd3b3a60c3b9e070e643efedd38a8c58ec7))
    - Warn if glyph not exists ([`15d65f1`](https://github.com/Icemic/huozi-rs/commit/15d65f1df63693709a76d86d22dba99d81727211))
    - Properly handles characters larger than 1em in width ([`4645e32`](https://github.com/Icemic/huozi-rs/commit/4645e32f18284fc12ac3cc2e1ae27a3cc07a93c6))
    - Texture gen example ([`4e1fd91`](https://github.com/Icemic/huozi-rs/commit/4e1fd9161a3572585fec8dafc61323d697864fbc))
    - Shader buffer size ([`c34827e`](https://github.com/Icemic/huozi-rs/commit/c34827e2ad9d4559a483f999aeb50033745e1706))
    - Fix ([`35f1a4a`](https://github.com/Icemic/huozi-rs/commit/35f1a4ae6e4056d8f8e7c789a58423ecf0942158))
    - Make `wgpu` optional ([`5fb4c2f`](https://github.com/Icemic/huozi-rs/commit/5fb4c2f4453a9a166c376a5e39e23df0e0b2b16f))
    - Better texture generation example ([`e48cda3`](https://github.com/Icemic/huozi-rs/commit/e48cda3a49bfa22587cbe1a5cc16236057d4f54c))
    - Critical bug causes render wrong ([`a06bd72`](https://github.com/Icemic/huozi-rs/commit/a06bd725395b60b12fb3896c19a12ad4795b8194))
    - Texture use constant as size ([`9061e7a`](https://github.com/Icemic/huozi-rs/commit/9061e7abae2679bdd1e2dcd8e6888d05cdba4e5f))
    - Implement color to [f32;4] with trait ([`6ca41fc`](https://github.com/Icemic/huozi-rs/commit/6ca41fc8a66aab188480365671e60afc15a636e3))
    - Support stroke and shadow ([`b204ed9`](https://github.com/Icemic/huozi-rs/commit/b204ed93a6c9630469e1a56e19c4844fdde826f8))
    - Add layouting time log ([`d3057d7`](https://github.com/Icemic/huozi-rs/commit/d3057d794ca712edb51a24da58ee3d9466de4e87))
    - Move color and buffer to vertex attribute ([`3e69da1`](https://github.com/Icemic/huozi-rs/commit/3e69da196173c1439183432b4deb0a434240da19))
    - Use fake INFINITY in edt algorithm ([`051dd80`](https://github.com/Icemic/huozi-rs/commit/051dd8007fd59fd28704d20418ef86370709c076))
    - Shader ([`e9c7dbc`](https://github.com/Icemic/huozi-rs/commit/e9c7dbc88dafdbe688ef72dd85e35e6fc17b3d3f))
    - Add features ([`810413d`](https://github.com/Icemic/huozi-rs/commit/810413de40e7129c2fe65127c69b8f029f7ff204))
    - Switch font extractor via features ([`f3418f8`](https://github.com/Icemic/huozi-rs/commit/f3418f8fa02b8920a8bd0d71b11fea713d227571))
    - Gamma value ([`b719c0b`](https://github.com/Icemic/huozi-rs/commit/b719c0b7b3aee04ff1e1800bfb9f1c90562da3d3))
    - Font extractor, ab_glyph implement ([`9a54ad6`](https://github.com/Icemic/huozi-rs/commit/9a54ad624b028ea8880092da883433ed775c6b39))
    - Fix ([`c7f553b`](https://github.com/Icemic/huozi-rs/commit/c7f553bff9f40a1dde50b24c2411975bbad27cbe))
    - Handling \n and \r ([`3b91363`](https://github.com/Icemic/huozi-rs/commit/3b91363e38f6e9a00ec1c48ccd50cd6be8c36c62))
    - Better texture vertex calculation with font size ([`1d490c6`](https://github.com/Icemic/huozi-rs/commit/1d490c64ca5ba4cc9cc035bc168b2434ac21d128))
    - Log font load time and sdf texture gen time ([`94d51a0`](https://github.com/Icemic/huozi-rs/commit/94d51a074b56cc8b6235e21a3a964c88b6d7eb1c))
    - Sdf generation params ([`f80b686`](https://github.com/Icemic/huozi-rs/commit/f80b686181658a29694b0b050fb3c64ff5b8ccdb))
    - Remove `page` in uniforms ([`1dcfcbd`](https://github.com/Icemic/huozi-rs/commit/1dcfcbd5b64dae8f5d416cd734a2fb52b725c2f2))
    - Wired border around rendered glyph ([`3326592`](https://github.com/Icemic/huozi-rs/commit/33265928eb2547fc5f0890b05259c4cf4bbb8744))
    - Basic layout ([`8e935ea`](https://github.com/Icemic/huozi-rs/commit/8e935ea48ce1f8aa8e3232e84a32392e0cbd28d9))
    - Tidy up codebase ([`87723c4`](https://github.com/Icemic/huozi-rs/commit/87723c4bb9866edf7dc3f5e1149d363a17f4357a))
    - Texture format ([`5691faf`](https://github.com/Icemic/huozi-rs/commit/5691faf1cff2a3a2ad9d6815ead206a1f0bf6fff))
    - Tidy up ([`e4dcdfd`](https://github.com/Icemic/huozi-rs/commit/e4dcdfd72639186ca0a22b4131ae9b25eaa414bc))
    - Cache sdf glyph with lru ([`9d8b9dc`](https://github.com/Icemic/huozi-rs/commit/9d8b9dcdd83c18efc073ebb9b13de5cc1e8ef58b))
    - Render example ([`58dbfc9`](https://github.com/Icemic/huozi-rs/commit/58dbfc96fab5c5109528d0088168d6a0db27a90b))
    - Sdf texture gen ([`26008f4`](https://github.com/Icemic/huozi-rs/commit/26008f4df915ce48b26ad783bf52935a85b9d47e))
    - Initial commit ([`810f26f`](https://github.com/Icemic/huozi-rs/commit/810f26f5440f1d97e84189ee7f680ff36bfc590e))
</details>

