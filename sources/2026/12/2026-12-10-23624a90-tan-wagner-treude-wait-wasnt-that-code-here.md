---
type: source
title: Tan, Wagner, Treude, 'Wait, wasn't that code here before? Detecting Outdated Software Documentation', arXiv 2307.04291 (tool paper on DOCER), PDF text
description: Saved copy of https://arxiv.org/abs/2307.04291
media_type: text/plain
size: 20210
sha256: ec28d896f67441ac776c7f11bb3a2180915807ff8d19df932785121a0e5a41bd
previous_sha256: 23624a90bfcc43393d031db17d35604652998bdd0da9a887fa939aa2094450ae
sources:
  - id: web
    resource: https://arxiv.org/abs/2307.04291
    last_modified: 2026-12-10T21:21:21Z
    retrieved: 2026-12-10T21:21:21Z
generated: {by: km-research, at: 2026-12-10T21:21:21Z}
---

arXiv:2307.04291v1 [cs.SE] 10 Jul 2023

Wait, wasn’t that code here before?
Detecting Outdated Software Documentation
Wen Siang Tan

Markus Wagner

Christoph Treude

School of Computer Science
University of Adelaide
Adelaide, SA, Australia
wensiang.tan@adelaide.edu.au

Department of Data Science & AI
Monash University
Melbourne, VIC, Australia
markus.wagner@monash.edu

School of Computing and Information Systems
The University of Melbourne
Melbourne, VIC, Australia
christoph.treude@unimelb.edu.au

Abstract—Encountering outdated documentation is not a rare
occurrence for developers and users in the software engineering
community. To ensure that software documentation is up-to-date,
developers often have to manually check whether the documentation needs to be updated whenever changes are made to the
source code. In our previous work, we proposed an approach to
automatically detect outdated code element references in software
repositories and found that more than a quarter of the 1000
most popular projects on GitHub contained at least one outdated
reference. In this paper, we present a GitHub Actions tool that
builds on our previous work’s approach that GitHub developers
can configure to automatically scan for outdated code element
references in their GitHub project’s documentation whenever a
pull request is submitted.
Video—https://www.youtube.com/watch?v=4cA10vdlmns
Index Terms—software repositories, outdated documentation,
outdated references, code elements, workflow automation

I. I NTRODUCTION
Not only developers but also users often find encountering
outdated software documentation a frustrating experience. In
our previous work [1], we found that 28.9% of the top 1000
most popular projects1 on GitHub contain at least one outdated
reference to source code in their documentation. In the same
paper, we proposed an approach named DOCER (Detecting
Outdated Code Element References) to automatically detect
outdated code element references in software repository documentation. The approach works by extracting code element
references from documentation (README and wiki pages)
using a list of regular expressions. These extracted references
include variables, functions and class names found in the documentation such as HttpClient, Promise.reject(err) and
ArrayList<String>. To determine if a reference is outdated,
we match the reference to two revisions of the source code: the
repository snapshot when the documentation was last updated
and the current revision. We compare the number of instances
found in the two versions and flag the reference as outdated if
it existed in the snapshot but is no longer found in the current
revision. Figure 1 shows an overview of the DOCER approach.
In our previous paper, we provided an implementation
that developers can use to scan for outdated code element
references. However, running the script whenever new changes
are proposed may be mundane and repetitive. To simplify this
1 Top 1000 projects ranked by the number of stars

Fig. 1. Overview of the DOCER approach introduced in our previous paper

process, we created a tool based on GitHub Actions workflow
that is automatically triggered whenever a pull request is
submitted to the repository. This workflow automates all the
steps mentioned above and reports outdated references by
commenting on the pull request.
In the following sections of this paper, we provide an indepth introduction to the tool’s implementation (Section II),
and describe real-world examples where the DOCER approach
successfully detected outdated documentation (Section III).
Limitations of the tool are discussed in Section IV before we
conclude the paper with related (Section V) and future work
(Section VI).
II. T OOL
In this section, we introduce: (1) the GitHub Actions
workflow that the tool is based on, (2) an example repository
showing how the tool can be configured to run whenever a
pull request is submitted, and (3) how false positives reported
by the tool can be ignored.
A. Implementation
GitHub Actions,2 a feature on GitHub, enables developers to
automate workflows based on events. This feature is typically
employed for building Continuous Integration and Continuous
Delivery (CI/CD) pipelines. We created the tool using GitHub
Actions because it provides developers a convenient way to
integrate the tool with existing GitHub projects. Developers
also have the flexibility to configure their projects in a way
that the tool automatically scans for outdated code element
references in their documentation, whenever a pull request is
submitted.
2 https://github.com/features/actions

The workflow is defined by a YAML file3 containing a series
of actions that gets executed when the workflow is triggered.
To begin, we list the name of the workflow (DOCER), the
events that trigger the workflow (pull requests), followed by
the name of the GitHub-hosted runner4 (latest Long Term
Support version of Ubuntu) and the permissions needed for
the job (read repository contents and write to pull requests).
name: DOCER
on: pull_request
jobs:
run:
runs-on: ubuntu-latest
permissions:
contents: read
pull-requests: write
steps:

The rest of the file defines the steps to execute in the workflow. Three repositories are cloned on the runner (repositories
containing the source code, wiki pages, and scripts for the
analysis) using a GitHub Action named checkout.5
- name: Checkout repository
uses: actions/checkout@v3
with:
repository: ${{ github.repository }}
ref: ${{ github.event.pull_request.head.sha }}
path: repo
fetch-depth: 0
- name: Checkout wiki
continue-on-error: true
uses: actions/checkout@v3
with:
repository: ${{ github.repository }}.wiki
path: wiki
- name: Checkout tool
uses: actions/checkout@v3
with:
repository: wesleytanws/DOCER_tool
path: tool

In the case where merging the pull request may result in
outdated documentation, the workflow uses a GitHub Action
named github-script6 to post a comment on the pull request
listing the potentially outdated references.
- name: Comment on pull request
if: ${{ env.report }}
uses: actions/github-script@v6
env:
report: ${{ env.report }}
with:
script: |
github.rest.issues.createComment({
issue_number: context.issue.number,
owner: context.repo.owner,
repo: context.repo.repo,
body: process.env.report
})

Figuring out why a code element reference has been flagged
as potentially outdated can be challenging, especially when
there are numerous modifications in the pull request. This final
step uploads the report and summary files to GitHub using a
GitHub Action named upload-artifact,7 allowing developers to
view the full report.
- name: Upload artifact
if: ${{ env.report }}
uses: actions/upload-artifact@v3
with:
name: report
path: |
output/report.csv
output/summary.csv
output/summary.md

The GitHub repository, which includes the workflow outlined above and the source code for the DOCER TOOL tool,
is available for public access.8 Figure 2 summarises the steps
defined by the workflow.

Once the repositories are cloned, the runner possesses all the
necessary files to scan for outdated references. The workflow
then commences the analysis, installs the necessary Python
packages used by the report, generates the report and finally
stores the results in an environment variable.
- name: Run tool
run: |
bash tool/analysis.sh
pip install pandas
pip install numpy
echo 'report<<EOF' >> $GITHUB_ENV
python tool/report.py ${{ github.repository }} \
${{ github.run_id }} >> $GITHUB_ENV
echo 'EOF' >> $GITHUB_ENV

Fig. 2. Overview of the steps automated using the tool

3 https://yaml.org/
4 https://docs.github.com/en/actions/using-github-hosted-runners/
about-github-hosted-runners
5 https://github.com/actions/checkout

6 https://github.com/actions/github-script
7 https://github.com/actions/upload-artifact
8 https://github.com/wesleytanws/DOCER tool/tree/v1.0.1

B. Adding to GitHub projects
To demonstrate how the GitHub Actions tool works, we will
integrate the tool with an example repository with three files
(Figure 3):
• README.md documents the mathematical functions defined

in arithmetic.py
• arithmetic.py defines the mathematical functions
• main.py calls the functions defined in arithmetic.py

Integrating the tool to a repository is as convenient
as copying the YAML file defining the workflow9 to the
.github/workflows folder. Suppose a pull request as shown
in Figure 4 is submitted to the repository.

Fig. 4. Pull request showing the incoming changes

Fig. 5. Comment on the pull request listing the potentially outdated code
element references

Fig. 3. Files in the example repository for tool demonstration

Looking at the pull request submitted, two files in the
repository have been modified. In arithmetic.py, the subtract
and divide functions were removed and a new power function
was added. Similarly, the main.py file was modified to remove
the subtract function and the chained multiply functions were
refactored into a power function. Notice that the tool reports
that continuing to merge the pull request may result in two
outdated references in the documentation (Figure 5). This
discrepancy arises because the README file was not updated
to reflect the removal of ‘divide’ and ‘subtract’ functions from
the source code.
9 https://github.com/wesleytanws/DOCER tool/blob/v1.0.1/DOCER.yml

Fig. 6. Updated README file including the new power function and listing
the deleted functions as deprecated

To keep the documentation up-to-date, we can simply remove the two outdated references in the README file. Better
still, we can document the new function and mention that the
two functions are now deprecated as shown in Figure 6.
C. Excluding code elements
One useful feature that we added to the tool is the ability to
exclude certain code elements from the report, which allows
developers to stop keeping track of code elements that have
been determined to be false positives. Developers can add a
list of code elements separated by newlines in a file named
.DOCER_exclude located at the root of the repository. Code
elements in the exclude list will be ignored by the tool when
scanning for outdated references.

b) False positives: In another Google project google/clif
(Figure 9), a CMake flag was removed from the source
code but the documentation was not updated. The developer
responded that the flag is no longer required in the source code
but it is still relevant for users that have installed multiple
versions of Python to configure the installation directory
correctly.12 A false positive was reported in the google/gnostic
project (Figure 10) where the code element text_out was
deleted from the source code. Although the code element is
no longer found in the source code, the functionality remains
in the program logic. This leads to the code element reference
getting falsely flagged as outdated.13

III. E XAMPLES
In our previous work [1], we evaluated the approach’s usefulness in real-world software projects by submitting GitHub
issues to 15 different projects. Here, we present two examples
of true positives and false positives in the issues submitted [1].
DOCER TOOL automates the creation of such notifications.
a) True positives: The google/cctz project was one of the
15 projects that responded positively to our GitHub issue.10 All
code element instances int64_t were removed from the source
code in one of the commits but the documentation continued to
reference the deleted code element. In response to our GitHub
issue, the developer updated the documentation to align with
the changes in the source code (Figure 7). In the google/hsportray project, the function prettyShow was renamed to
showPortrayal in the source code, but the README file
was not updated (Figure 8). We alerted the developers of this
discrepancy, and the issue was fixed subsequently.11

Fig. 9. False positive: still relevant for users with multiple Python versions

Fig. 10. False positive: functionality remains in the program logic

IV. L IMITATIONS

Fig. 7. True positive: data type updated in the documentation

Fig. 8. True positive: function name updated in the documentation

Trying to understand and use documentation which features code elements that do not exist is just one of many
frustrations that software developers encounter when they are
confronted with outdated documentation. Addressing this particular frustration is the goal of DOCER TOOL. Other forms
of outdated documentation, such as inaccurate descriptions
of the functionality of code elements or not-yet-documented
code elements, are beyond the scope of our current work.
DOCER TOOL is currently limited to detecting outdated
documentation in GitHub (README and wiki pages) and
would not be able to find issues in documentation hosted externally. DOCER TOOL detects code elements in documentation
using a set of regular expressions from previous work. These
regular expressions have not been validated on all possible
programming languages and refining them to work on popular
programming languages is part of our future work.

10 https://github.com/google/cctz/issues/210

12 https://github.com/google/clif/issues/52

11 https://github.com/google/hs-portray/issues/7

13 https://github.com/google/gnostic/issues/273

Our tool may sometimes falsely categorised references as
outdated due to limitations of the approach. For example, the
change log of a project may contain references to deleted code
elements in the source code. However, these references should
not be flagged as outdated as they only serve as a notice. As
a workaround, developers can add the code elements to the
.DOCER_exclude file to avoid the tool reporting the references
as outdated. In addition, our tool only detects code elements
written as text. Other kinds of outdated documentation such as
images and videos in the documentation cannot be detected.
V. R ELATED W ORK
There are numerous existing work related to detecting and
fixing inconsistencies between source code and documentation, with source code comments being one of the main
focuses. Wen et al. [2] conducted an empirical study of 1500
Java systems, citing deprecation and refactoring as causes of
code-comment inconsistencies. In one of the earliest attempts
to address these inconsistencies, Tan et al. [3] proposed
@tcomment, aiming to catch exceptions related to null values
in Javadoc comments. Ratol and Robillard [4] introduced
Fraco, a tool targeting source code comments and identifiers
renaming. Panthaplackel et al. [5] proposed a model that can
modify natural language comments based on source code
changes, outperforming existing comment generation models.
Other work related to documentation but not limited to
source code comments include D OC R EF by Zhong and Su [6].
Combining natural language tools and code analysis techniques to identify discrepancies between source code and
documentation, D OC R EF was able to detect more than 1000
errors in API documentation. Designed to report documentation changes, AdDoc by Dagenais and Robillard [7] uses
traceability links to identify changes to the documentation
that deviate from existing code patterns. Using static program
analysis, Zhou et al. [8] proposed a framework DRONE, that
automatically discovers defects in Java API documentation and
generates helpful recommendations. Another work addressing
API documentation is FreshDoc by Lee at al. [9]. By using a
grammar parser and analysing multiple source code versions,
FreshDoc can automatically update class, method and field
names found in the documentation.
In contrast to these approaches and to the best of our
knowledge, DOCER TOOL is the first tool which attempts to
prevent inconsistent and outdated documentation by alerting
software developers before their documentation becomes outdated. We accomplish this through a GitHub Action which is
GitHub’s implementation of a software bot [10]. Software bots
have recently attracted the attention of the software engineering research community, with a particular focus on code review
bots which—similar to DOCER TOOL—comment on pull requests. For example, Wessel et al. [11] found that the adoption
of code review bots increases the number of monthly merged
pull requests, decreases monthly non-merged pull requests, and
decreases unnecessary communication among developers. Our
goal with DOCER TOOL is to enable code review bots to also
decrease the amount of outdated documentation.

VI. F UTURE W ORK AND C ONCLUSION
In this paper, we presented DOCER TOOL that developers
can use to automatically scan for outdated code element
references. The tool analyses the repository and generates a
report on the state of code element references whenever a pull
request is submitted. If merging the pull request results in
outdated references in the documentation, the tool will upload
the report and comment on the pull request alerting developers
of the situation. Developers can choose to fix the outdated
references in their documentation, or add the references to the
exclude list if they have been determined to be false positives.
As mentioned in Section IV, refining the list of regular
expressions used to detect code elements is part of our future
work. One such refinement could be ensuring that the regular
expressions can accurately extract code elements found in
popular programming languages such as JavaScript, Python
and Java. In addition, several improvements can be made to
the tool. Adding a feature where developers can reply to the
tool’s comment for code elements they do not want to keep
track of could be helpful. The tool will then automatically
add the code elements to the project’s exclude list. Another
improvement could be adding a file that defines a list of
documentation files to exclude, e.g. wiki page that contains
the project’s change log. Expanding the tool to not only work
on GitHub, but also other version control platforms is another
direction worth exploring. This allows more developers to scan
for outdated code element references in their projects.
R EFERENCES
[1] W. S. Tan, M. Wagner, and C. Treude, “Detecting outdated code
element references in software repository documentation,” arXiv preprint
arXiv:2212.01479, 2022.
[2] F. Wen, C. Nagy, G. Bavota, and M. Lanza, “A large-scale empirical
study on code-comment inconsistencies,” in Proc. Int’l. Conf. on Program Comprehension, 2019, pp. 53–64.
[3] S. H. Tan, D. Marinov, L. Tan, and G. T. Leavens, “@tcomment:
Testing Javadoc comments to detect comment-code inconsistencies,” in
Proc. Int’l. Conf. on Software Testing, Verification and Validation, 2012,
pp. 260–269.
[4] I. K. Ratol and M. P. Robillard, “Detecting fragile comments,” in
Proc. Int’l. Conf. on Automated Software Engineering, 2017, pp. 112–
122.
[5] S. Panthaplackel, P. Nie, M. Gligoric, J. J. Li, and R. Mooney, “Learning
to update natural language comments based on code changes,” in
Proc. Annual Meeting of the Association for Computational Linguistics,
2020, pp. 1853–1868.
[6] H. Zhong and Z. Su, “Detecting API documentation errors,” in
Proc. Int’l. Conf. on Object Oriented Programming Systems Languages
& Applications, 2013, pp. 803–816.
[7] B. Dagenais and M. P. Robillard, “Using traceability links to recommend
adaptive changes for documentation evolution,” IEEE Transactions on
Software Engineering, vol. 40, no. 11, pp. 1126–1146, 2014.
[8] Y. Zhou, C. Wang, X. Yan, T. Chen, S. Panichella, and H. C. Gall,
“Automatic detection and repair recommendation of directive defects in
Java API documentation,” IEEE Transactions on Software Engineering,
vol. 46, no. 9, pp. 1004–1023, 2020.
[9] S. Lee, R. Wu, S.-C. Cheung, and S. Kang, “Automatic detection and
update suggestion for outdated API names in documentation,” IEEE
Transactions on Software Engineering, 2019.
[10] C. Lebeuf, M.-A. Storey, and A. Zagalsky, “Software bots,” IEEE
Software, vol. 35, no. 1, pp. 18–23, 2017.
[11] M. Wessel, A. Serebrenik, I. Wiese, I. Steinmacher, and M. A. Gerosa,
“Effects of adopting code review bots on pull requests to oss projects,”
in Proc. Int’l. Conf. on Software Maintenance and Evolution, 2020, pp.
1–11.
