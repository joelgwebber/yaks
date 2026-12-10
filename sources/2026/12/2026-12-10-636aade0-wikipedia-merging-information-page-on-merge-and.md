---
type: source
title: 'Wikipedia: Merging (information page on merge-and-redirect practice)'
description: Saved copy of https://en.wikipedia.org/wiki/Wikipedia:Merging
media_type: text/markdown
size: 18491
sha256: 636aade0bde8102e59d550b904210a72429a9630ad7113eacab7de082f796658
sources:
  - id: web
    resource: https://en.wikipedia.org/wiki/Wikipedia:Merging
    last_modified: 2026-12-10T21:21:29Z
    retrieved: 2026-12-10T21:21:46Z
generated: {by: km-research, at: 2026-12-10T21:21:46Z}
---

From Wikipedia, the free encyclopedia

"WP:MERGE" redirects here. For the WikiProject, see Wikipedia:WikiProject Merge. For merging page histories, see Wikipedia:History merging.

Wikipedia information page

| | This is an information page . It is not a Wikipedia policy or guideline ; rather, its purpose is to explain certain aspects of Wikipedia's norms, customs, technicalities, or practices. It may reflect varying levels of consensus . | Shortcuts - H:M H:M - WP:MERGE WP:MERGE |

A merge
or merger
is the process of uniting two or more articles into a single article. It is done by copying some or all content from the source article(s) into the destination article and then replacing the source article with a redirect to the destination article.

## Nominating articles for merging

Shortcuts

- WP:BOMWP:BOM

- WP:BOLDMERGEWP:BOLDMERGE

Any editor can perform a merge. If merging is obviously needed and is not controversial, editors are encouraged to be bold and simply do it themselves by following the merging instructions below. You do not need anyone's permission or prior discussion to proceed, especially if the merge satisfies one or more of the reasons to merge articles. While bold merges may be reverted entirely, the process and the discussion after the revert often result in better articles. (However, if there is an open AfD discussion for the article—whether it is for merging or otherwise—wait for it to be closed before merging.)

Shortcut

- WP:MERGEPROPWP:MERGEPROP
If you have reason to believe that merging an article is controversial, nominate it for merging at AfD. If you want to nominate more than one article for merging into one or more destination articles, you can do so in the same nomination! The main reason that the merge backlog includes hundreds of articles is because the people who support the merge neglect to undertake this final step. Any editor, including the editor who originally proposed the merge, is permitted to perform a merge in accordance with consensus, as merging articles does not require intervention from an administrator.

While young or short articles and stubs that only differ in wording should be boldly merged immediately, long and well-developed articles that concern controversial topics are often discussed first. If you want to first gauge whether there is opposition to a potential merge or want to hear other editors' opinions before nominating the article, you can seek input through standard consensus-building venues, such as the destination article's talk page or Wikipedia talk:Articles for deletion.

## Reasons to merge articles

Shortcut

- WP:MERGEREASONWP:MERGEREASON

There are several good reasons to merge articles:

"WP:DUPLICATE" redirects here. For other uses, see Wikipedia:Duplicate (disambiguation).

-
Shortcut

- WP:DUPWP:DUP
Duplicate: There are two or more articles on the same subject and with the same scope, also known as redundant content forks. If the content fork was unjustified, the article created more recently should be merged into the older one. If a duplicate article was created recently, it may also be a candidate for A10 speedy deletion.

-
Shortcut

- WP:OVERLAPWP:OVERLAP
Overlap: There are two or more articles on related subjects that have a large overlap and might be redundant. Wikipedia is not a dictionary; there does not need to be a separate entry for every concept. For example, "flammable" and "non-flammable" can both be explained in an article on flammability.

-
Shortcut

- WP:SHORTTEXTWP:SHORTTEXT
Short text: If an article is very short and is, in your opinion as editor, unlikely to be expanded within a "reasonable" (unspecified) amount of time, it often makes sense to merge it into a article on a broader topic.

-
Shortcut

- WP:MERGECONWP:MERGECON
Context: Some topics that are independently notable are best covered in the same article in order to better serve reader understanding. For example, if a short article requires the background material or context from a broader article in order for readers to understand it, it can be merged into the broader article.

-
Shortcut

- WP:MERGENOTWP:MERGENOT
Insufficient notability: Articles about non-notable topics can have content which if added to another article would make that article better. For example, relatives of celebrities who are otherwise not notable are generally covered in a section of the article on the celebrity.

## Reasons to not merge articles

Shortcut

- WP:NOMERGEWP:NOMERGE
Merging should be avoided if:

- The resulting article would be too long or "clunky";

- The separate topics could be expanded into longer standalone (but cross-linked) articles;

- The topics are discrete subjects and deserve their own articles even if short

## Procedure

Shortcut

- WP:PROMERGEWP:PROMERGE

When performing a merge, remember to attribute copied content by linking to the source article in your edit summaries, as described below.
To merge two articles, follow these steps:

- Copy all or some of the content from the source article and paste it in an appropriate location at the destination article.[a] Then, immediately publish your edit, even if some parts are duplicated or it looks messy. In your edit summary, include a link to the source article and to the AfD discussion (unless this is a bold merge):
[[H:M|Merged content]] from [[ SOURCE ARTICLE ]]; see its history for [[WP:CWW|attribution]].

- Do any necessary rearranging and copy editing ideally in a second edit, to simplify attribution. In this edit, also remove any leftover templates from the destination article, like {{Being merged from}} or {{In use}}.

- Finally, blank the source article whose content you just copied, and replace it with a redirect:

- To do this more quickly, you can install the easy-merge script and reload the source article. Then, click the "easy-merge" link in the "Tools" section of your sidebar, enter the name of the destination article or section, and keep this option enabled:

Redirect this page to the target page

If you want to enable other options, read the optional step 5 below, otherwise simply click Submit.

- To do it manually instead, replace everything in the source article with:

```
#REDIRECT [[ DESTINATION ARTICLE ]]
{{R cat|
{{R from merge}}
}}
```

or, if you merged the content to a section:

```
#REDIRECT [[ DESTINATION ARTICLE#SECTION NAME ]]
{{R cat|
{{R from merge}}
{{R to section}}
}}
```

Then, publish your changes. If the merge was previously discussed, you can include a link to the discussion in your edit summary:
[[H:M|Merged content]] into [[ DESTINATION ARTICLE ]].

And that's it! You've successfully merged two articles!

### Optional steps

Shortcut

- WP:POSTMERGEWP:POSTMERGE
These additional steps are not necessary nor required:

- If the source article has a talk page, reconcile the talk page banners. Move any previously added {{Merged-from}} and {{Copied}} templates to the destination's talk page and copy the various {{WikiProject}} templates to the destination. If the merge was discussed at AfD but you are merging it to a different destination than the one selected by the closer, remove the {{Afd-merge from}} template from the talk page of the destination selected by the closer.

- Tag the talk pages with the relevant notices for posterity.

- If the merge was not discussed at Articles for deletion (for example if it's a bold merge or if it was discussed elsewhere), you can optionally note that the merge has taken place by adding a tag to the articles' talk pages:

- This action is performed automatically when using the easy-merge script; simply enable these two options and click Submit:
Add {{merged-from}} to talk page of target page
Add {{merged-to}} to talk page of this page

- To do it manually, place {{Merged-from|SOURCE ARTICLE|December 2026}} atop the destination's talk page and {{Merged-to|DESTINATION ARTICLE|December 2026}} atop the source's talk page.[b]

- However, if the merge was discussed at AfD and the {{Afd-merge from}} template is already on the destination's talk page, do not add another banner to the destination's talk page. However, you can optionally add a tag to the source article's talk page:

- If you are using the easy-merge script, simply keep this option disabled:
Add {{merged-from}} to talk page of target page
You can optionally enable the other one, and then click Submit.

- To do it manually, place {{Merged-to|DESTINATION ARTICLE|December 2026}} atop the source's talk page.

-
Check whether you have moved any non-free files to the destination article. In the rare cases where there are any, the article mentioned in the rationale should be updated to the destination article's per the non-free content criteria. You can recognise non-free files from their file descriptions, as they have a red copyright icon and a non-free use rationale (a summary box with Non-free use rationale in the title, or a Fair use section: see these examples).

- Fix any double redirects found at Special:WhatLinksHere. There are a few bots that do this automatically, but it may take a few hours.

If you've performed these optional steps, there's nothing else you can possibly do, besides improving the article further or merging another article!

Shortcut

- WP:AFDMERGEWP:AFDMERGE

When the merge is a result of a formal discussion at Articles for deletion, editors should not add a new banner to the destination's talk page or change the existing one (see the optional step 5b above). These notices are usually added automatically by the closer and are updated automatically by AnomieBOT several hours after the merge is complete (example diff). These templates inform users involved in those pages that content is to be merged as a result of an AfD discussion. Note that it is any editors' job, not necessarily the closing editors' job, to perform the merge. If these templates have been changed, removed, or if they are not already on the talk pages, you can optionally place this atop the source article's talk page:

```
{{Afd-merge to |DESTINATION ARTICLE |discuss=AFDDISCUSSION |date={{subst:CURRENTMONTHNAME}} {{subst:CURRENTYEAR}} }}
```

Similarly, you can place this template atop the destination's talk page:

```
{{Afd-merge from |SOURCE ARTICLE |discuss=AFDDISCUSSION |date={{subst:CURRENTMONTHNAME}} {{subst:CURRENTYEAR}} }}
```

## Merging pages in non-article namespaces

Shortcut

- WP:MERGENSWP:MERGENS

Pages in certain other namespaces can also be merged, usually also on a bold basis, but merging on a consensus basis relies on different venues. Most templates can be explicitly nominated for merging at Templates for discussion. The Categories for discussion process governs category merges; these fall entirely outside the scope of this page because "merging" categories is not merging in the usual sense (and is not done boldly either). For most other namespaces, the counterpart to AfD is Miscellany for deletion, which does not accept merge nominations; for controversial proposals to merge miscellaneous pages, alternative means of publicizing discussion have to be used.[c] However, a deletion discussion at that venue can yield "merge" as an alternative to deletion.

## Notes

- ↑ If the merge is very large and will take you a long time to fully clean up, you can let other editors know by placing the {{In use}} notice atop the destination article.

- ↑ To collapse many similar merge banners into one, experienced users may alternatively place the {{Copied}} template atop one or both talk pages: {{Copied |merge=yes |from= |from_oldid= |to= |to_oldid= |to_diff= |date=December 2026}}

- ↑ A 2026 RfC resulted in no consensus to allow miscellaneous merges at MfD, nor on mandating any specific alternative method for discussing miscellaneous merges.

## See also

### Backlog

Articles proposed for merging
(refresh)
Subtotals

| November 2026 | 77 |

| December 2026 | 152 |

| Undated articles | 0 |

All articles
229

- Category:Articles proposed for merging lists articles that have been nominated for merging but haven't reached consensus

- Category:Articles with consensus to merge lists articles with AfD discussions closed with consensus to merge

- Wikipedia:Merge report lists pending merges that require human attention due to a procedural error

- WikiProject Merge, used to coordinate the clearing of the merge backlog

Jump to a random article with consensus to merge!
Merge a random article!

### Merge templates

| - v - t - e Articles for deletion templates |

| User talk notifications | - { { AfD notice } } if the nominator did not do it themselves - { { Merge notice } } quicker to use for merge proposals - { { Afd-welcome } } for new participant - { { Uw-notvote } } warning |

| Nominated article | - { { Article for deletion/dated } } discussion banner, generated using: - { { subst:Article for deletion } } first nomination - { { subst:Merge to } } quicker to use for merge proposals - { { subst:AfDx } } second, third, etc. - After the discussion is closed: - { { Being merged to } } needs to be merged into another article - { { R from merge } } redirected because it has been merged - { { Cleanup AfD } } cleanup required after AfD - { { Draftified after AfD discussion } } notice on the now-draft page - { { Db-g4 } } article has not been deleted - { { Db-xfd } } page has not been deleted |

| Nominated article's talk page | - { { Old XfD multi } } past nominations - { { Merged-to } } merged into another article - { { Old merge } } previous informal merge discussions - { { Blank and redirect notice } } article was redirected - { { Article history } } article promotions and demotions |

| Target article | - { { Merge from } } merge into this article - { { Being merged from } } an article needs to be merged here |

| Target's talk page | - { { Afd-merge from } } Post AfD merge needed; for destination talk page; use { { Afd-merge to } } on source page - { { Afd-merged-from } } contents merged from another article - { { Copied } } merge completed from another article, for informal merges - { { Merged-from } } merge completed from another article, for informal merges - { { History merge } } history merge still needed |

| Discussion page notifications | - { { Prior XfD discussions } } gray box listing previous discussions - { { Prior AfD discussions } } gray box listing previous AfD discussions - { { Not a ballot } } discussion clarification - { { Sock vote } } participant is a sockpuppet - { { Duplicate vote } } participation voted twice - { { Page creator } } participant created the nominated article - { { Single-purpose account } } participant has few edits - { { Deletion sorting } } debate added to AfD sorting list - { { Editor has a conflict of interest } } participant is involved - { { subst:Closing } } closing in process - { { XfD discussion courtesy blanked } } sensitive discussion blanked |

| Miscellaneous | - { { Merge progress } } progress counter for Category:Articles proposed for merging subpages - { { AfD button } } to jump to an AfD discussion - { { Merge backlog } } button to jump to a merge discussion |

| - Templates for: - Deletion review - Proposed deletion - Speedy deletion |

### Other guides

- Wikipedia:Splitting

- Wikipedia:Moving a page

- Wikipedia:Section move

- Wikipedia:Content forks, on duplicated content in acceptable and unacceptable cases

- Wikipedia:Copying within Wikipedia, more details on copyright issues

- Wikipedia:Merge and delete, on deleting the source article instead of redirecting

- Wikipedia:History merging, if they have not been edited in parallel, some merged articles may also be history merged

- Wikipedia:Articles for merging, a failed proposal for a different discussion process

- m:Association of Mergist Wikipedians

- m:Implicit merger

- m:Mergism

- m:Separatism

- Wikipedia:Proposed article mergers, previous process for proposing a merge

## Notes

| - v - t - e Wikipedia help pages |

| - Visit the Teahouse or the Help desk for an interactive Q & A forum. - FAQs (?) - Reference desks (?) - Noticeboards (?) - Cheatsheet (?) - Directories (?) - Village pumps (?) |

| About Wikipedia (?) | - Administration - Purpose - Principles - Policies and guidelines - What Wikipedia is not - Disclaimer ( parental advice ) - Making requests - Who writes Wikipedia? |

| Help for readers (?) | - FAQ - Copyright - Glossary - Mobile access - Navigation - Other languages - Saved pages - Searching - Students - Viewing media |

| Contributing to Wikipedia (?) | - Advice for young editors - Avoiding common mistakes - Etiquette - Simplified Manual of Style - Simplified rule-set - "Ignore all rules" - "The rules are principles" - Style-tips - Tip of the day - Your first article ( article wizard ) |

| Getting started (?) | - Why create an account? - Introductions by topic - Graphics tutorials - Picture tutorial - IRC (live chat) tutorial - VisualEditor user guide |

| Dos and don'ts (?) | - Accessibility - Biographies - Biographies (living) - Categorization - Consensus - Discussions - Disambiguation - Images - Leads - Links - Lists - References - Tables - Titles (of articles) |

| How-to pages and information pages (?) | - Appealing blocks - Article deletion - Categories - Citations/references - Referencing for beginners - Citation Style 1 - Cite errors - References and page numbers - Convert - Diff - Editing - Minor edit - toolbar - edit conflict - Find sources - Files - Footnotes - Image deletion - Infoboxes - Linking ( link color ) - Logging in - Merging - New page review - Page name - Renaming pages - Redirect - Passwords - Email confirmation - Reverting - Simple vandalism cleanup - Talk pages ( archiving - simple archiving ) - User contributions - WP search protocol |

| Coding (?) | - Wiki markup - Barcharts - Calculations - Characters - Columns - Elevation - Hidden text - HTML - Lists - Magic words - Music symbols - Sections - Sounds - Tables - Templates - Transclusion - URL - Visual files |

| Directories (?) | - Abbreviations - AI - Departments - Editor's index - Essays - FAQs - Glossary - Guidelines - Manual of Style - Policies - Tasks - Tips - Tools |

| Missing Manual Ask for help on your talk page (?) |

Retrieved from "https://en.wikipedia.org/w/index.php?title=Wikipedia:Merging&oldid=1390507571"

Categories:

- Wikipedia information pages

- Wikipedia maintenance

- Wikipedia merging

- WikiProject Merge
Hidden category:

- Wikipedia semi-protected project pages
