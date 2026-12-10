---
type: source
title: Tan, Wagner, Treude, 'Wait, wasn't that code here before? Detecting Outdated Software Documentation', arXiv 2307.04291 (tool paper on DOCER), PDF text
description: Saved copy of https://arxiv.org/abs/2307.04291
media_type: text/plain
size: 28509
sha256: 23624a90bfcc43393d031db17d35604652998bdd0da9a887fa939aa2094450ae
sources:
  - id: web
    resource: https://arxiv.org/abs/2307.04291
    last_modified: 2026-12-10T21:21:16Z
    retrieved: 2026-12-10T21:21:16Z
generated: {by: km-research, at: 2026-12-10T21:21:16Z}
---

                                                       Wait, wasn’t that code here before?
                                                   Detecting Outdated Software Documentation
                                                    Wen Siang Tan                              Markus Wagner                                   Christoph Treude
                                            School of Computer Science               Department of Data Science & AI        School of Computing and Information Systems
                                               University of Adelaide                       Monash University                        The University of Melbourne
                                              Adelaide, SA, Australia                   Melbourne, VIC, Australia                     Melbourne, VIC, Australia
                                            wensiang.tan@adelaide.edu.au               markus.wagner@monash.edu                    christoph.treude@unimelb.edu.au



                                            Abstract—Encountering outdated documentation is not a rare




arXiv:2307.04291v1 [cs.SE] 10 Jul 2023
                                         occurrence for developers and users in the software engineering
                                         community. To ensure that software documentation is up-to-date,
                                         developers often have to manually check whether the documen-
                                         tation needs to be updated whenever changes are made to the
                                         source code. In our previous work, we proposed an approach to
                                         automatically detect outdated code element references in software
                                         repositories and found that more than a quarter of the 1000
                                         most popular projects on GitHub contained at least one outdated       Fig. 1. Overview of the DOCER approach introduced in our previous paper
                                         reference. In this paper, we present a GitHub Actions tool that
                                         builds on our previous work’s approach that GitHub developers
                                         can configure to automatically scan for outdated code element         process, we created a tool based on GitHub Actions workflow
                                         references in their GitHub project’s documentation whenever a
                                         pull request is submitted.                                            that is automatically triggered whenever a pull request is
                                            Video—https://www.youtube.com/watch?v=4cA10vdlmns                  submitted to the repository. This workflow automates all the
                                            Index Terms—software repositories, outdated documentation,         steps mentioned above and reports outdated references by
                                         outdated references, code elements, workflow automation               commenting on the pull request.
                                                                                                                  In the following sections of this paper, we provide an in-
                                                                  I. I NTRODUCTION
                                                                                                               depth introduction to the tool’s implementation (Section II),
                                            Not only developers but also users often find encountering         and describe real-world examples where the DOCER approach
                                         outdated software documentation a frustrating experience. In          successfully detected outdated documentation (Section III).
                                         our previous work [1], we found that 28.9% of the top 1000            Limitations of the tool are discussed in Section IV before we
                                         most popular projects1 on GitHub contain at least one outdated        conclude the paper with related (Section V) and future work
                                         reference to source code in their documentation. In the same          (Section VI).
                                         paper, we proposed an approach named DOCER (Detecting
                                         Outdated Code Element References) to automatically detect                                              II. T OOL
                                         outdated code element references in software repository doc-            In this section, we introduce: (1) the GitHub Actions
                                         umentation. The approach works by extracting code element             workflow that the tool is based on, (2) an example repository
                                         references from documentation (README and wiki pages)                 showing how the tool can be configured to run whenever a
                                         using a list of regular expressions. These extracted references       pull request is submitted, and (3) how false positives reported
                                         include variables, functions and class names found in the doc-        by the tool can be ignored.
                                         umentation such as HttpClient, Promise.reject(err) and
                                         ArrayList<String>. To determine if a reference is outdated,           A. Implementation
                                         we match the reference to two revisions of the source code: the          GitHub Actions,2 a feature on GitHub, enables developers to
                                         repository snapshot when the documentation was last updated           automate workflows based on events. This feature is typically
                                         and the current revision. We compare the number of instances          employed for building Continuous Integration and Continuous
                                         found in the two versions and flag the reference as outdated if       Delivery (CI/CD) pipelines. We created the tool using GitHub
                                         it existed in the snapshot but is no longer found in the current      Actions because it provides developers a convenient way to
                                         revision. Figure 1 shows an overview of the DOCER approach.           integrate the tool with existing GitHub projects. Developers
                                            In our previous paper, we provided an implementation               also have the flexibility to configure their projects in a way
                                         that developers can use to scan for outdated code element             that the tool automatically scans for outdated code element
                                         references. However, running the script whenever new changes          references in their documentation, whenever a pull request is
                                         are proposed may be mundane and repetitive. To simplify this          submitted.
                                           1 Top 1000 projects ranked by the number of stars                     2 https://github.com/features/actions
   The workflow is defined by a YAML file3 containing a series           In the case where merging the pull request may result in
of actions that gets executed when the workflow is triggered.         outdated documentation, the workflow uses a GitHub Action
To begin, we list the name of the workflow (DOCER), the               named github-script6 to post a comment on the pull request
events that trigger the workflow (pull requests), followed by         listing the potentially outdated references.
the name of the GitHub-hosted runner4 (latest Long Term
Support version of Ubuntu) and the permissions needed for             - name: Comment on pull request
the job (read repository contents and write to pull requests).          if: ${{ env.report }}
                                                                        uses: actions/github-script@v6
                                                                        env:
name: DOCER
                                                                          report: ${{ env.report }}
                                                                        with:
on: pull_request
                                                                          script: |
                                                                            github.rest.issues.createComment({
jobs:
                                                                              issue_number: context.issue.number,
  run:
                                                                              owner: context.repo.owner,
    runs-on: ubuntu-latest
                                                                              repo: context.repo.repo,
    permissions:
                                                                              body: process.env.report
      contents: read
                                                                            })
      pull-requests: write
    steps:
                                                                         Figuring out why a code element reference has been flagged
   The rest of the file defines the steps to execute in the work-
                                                                      as potentially outdated can be challenging, especially when
flow. Three repositories are cloned on the runner (repositories
                                                                      there are numerous modifications in the pull request. This final
containing the source code, wiki pages, and scripts for the
                                                                      step uploads the report and summary files to GitHub using a
analysis) using a GitHub Action named checkout.5
                                                                      GitHub Action named upload-artifact,7 allowing developers to
- name: Checkout repository                                           view the full report.
  uses: actions/checkout@v3
  with:                                                               - name: Upload artifact
    repository: ${{ github.repository }}                                if: ${{ env.report }}
    ref: ${{ github.event.pull_request.head.sha }}                      uses: actions/upload-artifact@v3
    path: repo                                                          with:
    fetch-depth: 0                                                        name: report
                                                                          path: |
- name: Checkout wiki                                                       output/report.csv
  continue-on-error: true                                                   output/summary.csv
  uses: actions/checkout@v3                                                 output/summary.md
  with:
    repository: ${{ github.repository }}.wiki
    path: wiki
                                                                         The GitHub repository, which includes the workflow out-
- name: Checkout tool                                                 lined above and the source code for the DOCER TOOL tool,
  uses: actions/checkout@v3                                           is available for public access.8 Figure 2 summarises the steps
  with:
    repository: wesleytanws/DOCER_tool                                defined by the workflow.
    path: tool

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
          ${{ github.run_id }} >> $GITHUB_ENV                                   Fig. 2. Overview of the steps automated using the tool
      echo 'EOF' >> $GITHUB_ENV

  3 https://yaml.org/
  4 https://docs.github.com/en/actions/using-github-hosted-runners/     6 https://github.com/actions/github-script

about-github-hosted-runners                                             7 https://github.com/actions/upload-artifact
  5 https://github.com/actions/checkout                                 8 https://github.com/wesleytanws/DOCER tool/tree/v1.0.1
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
to reflect the removal of ‘divide’ and ‘subtract’ functions from       Fig. 6. Updated README file including the new power function and listing
the source code.                                                       the deleted functions as deprecated

  9 https://github.com/wesleytanws/DOCER tool/blob/v1.0.1/DOCER.yml
   To keep the documentation up-to-date, we can simply re-                   b) False positives: In another Google project google/clif
move the two outdated references in the README file. Better             (Figure 9), a CMake flag was removed from the source
still, we can document the new function and mention that the            code but the documentation was not updated. The developer
two functions are now deprecated as shown in Figure 6.                  responded that the flag is no longer required in the source code
                                                                        but it is still relevant for users that have installed multiple
C. Excluding code elements                                              versions of Python to configure the installation directory
   One useful feature that we added to the tool is the ability to       correctly.12 A false positive was reported in the google/gnostic
exclude certain code elements from the report, which allows             project (Figure 10) where the code element text_out was
developers to stop keeping track of code elements that have             deleted from the source code. Although the code element is
been determined to be false positives. Developers can add a             no longer found in the source code, the functionality remains
list of code elements separated by newlines in a file named             in the program logic. This leads to the code element reference
.DOCER_exclude located at the root of the repository. Code              getting falsely flagged as outdated.13
elements in the exclude list will be ignored by the tool when
scanning for outdated references.
                            III. E XAMPLES
   In our previous work [1], we evaluated the approach’s use-
fulness in real-world software projects by submitting GitHub
issues to 15 different projects. Here, we present two examples
of true positives and false positives in the issues submitted [1].
DOCER TOOL automates the creation of such notifications.
      a) True positives: The google/cctz project was one of the
15 projects that responded positively to our GitHub issue.10 All        Fig. 9. False positive: still relevant for users with multiple Python versions
code element instances int64_t were removed from the source
code in one of the commits but the documentation continued to
reference the deleted code element. In response to our GitHub
issue, the developer updated the documentation to align with
the changes in the source code (Figure 7). In the google/hs-
portray project, the function prettyShow was renamed to
showPortrayal in the source code, but the README file
was not updated (Figure 8). We alerted the developers of this
discrepancy, and the issue was fixed subsequently.11


                                                                            Fig. 10. False positive: functionality remains in the program logic


                                                                                                    IV. L IMITATIONS
                                                                           Trying to understand and use documentation which fea-
                                                                        tures code elements that do not exist is just one of many
                                                                        frustrations that software developers encounter when they are
      Fig. 7. True positive: data type updated in the documentation     confronted with outdated documentation. Addressing this par-
                                                                        ticular frustration is the goal of DOCER TOOL. Other forms
                                                                        of outdated documentation, such as inaccurate descriptions
                                                                        of the functionality of code elements or not-yet-documented
                                                                        code elements, are beyond the scope of our current work.
                                                                        DOCER TOOL is currently limited to detecting outdated
                                                                        documentation in GitHub (README and wiki pages) and
                                                                        would not be able to find issues in documentation hosted exter-
                                                                        nally. DOCER TOOL detects code elements in documentation
                                                                        using a set of regular expressions from previous work. These
                                                                        regular expressions have not been validated on all possible
    Fig. 8. True positive: function name updated in the documentation   programming languages and refining them to work on popular
                                                                        programming languages is part of our future work.
  10 https://github.com/google/cctz/issues/210                            12 https://github.com/google/clif/issues/52
  11 https://github.com/google/hs-portray/issues/7                        13 https://github.com/google/gnostic/issues/273
   Our tool may sometimes falsely categorised references as                   VI. F UTURE W ORK AND C ONCLUSION
outdated due to limitations of the approach. For example, the        In this paper, we presented DOCER TOOL that developers
change log of a project may contain references to deleted code    can use to automatically scan for outdated code element
elements in the source code. However, these references should     references. The tool analyses the repository and generates a
not be flagged as outdated as they only serve as a notice. As     report on the state of code element references whenever a pull
a workaround, developers can add the code elements to the         request is submitted. If merging the pull request results in
.DOCER_exclude file to avoid the tool reporting the references    outdated references in the documentation, the tool will upload
as outdated. In addition, our tool only detects code elements     the report and comment on the pull request alerting developers
written as text. Other kinds of outdated documentation such as    of the situation. Developers can choose to fix the outdated
images and videos in the documentation cannot be detected.        references in their documentation, or add the references to the
                                                                  exclude list if they have been determined to be false positives.
                    V. R ELATED W ORK
                                                                     As mentioned in Section IV, refining the list of regular
   There are numerous existing work related to detecting and      expressions used to detect code elements is part of our future
fixing inconsistencies between source code and documenta-         work. One such refinement could be ensuring that the regular
tion, with source code comments being one of the main             expressions can accurately extract code elements found in
focuses. Wen et al. [2] conducted an empirical study of 1500      popular programming languages such as JavaScript, Python
Java systems, citing deprecation and refactoring as causes of     and Java. In addition, several improvements can be made to
code-comment inconsistencies. In one of the earliest attempts     the tool. Adding a feature where developers can reply to the
to address these inconsistencies, Tan et al. [3] proposed         tool’s comment for code elements they do not want to keep
@tcomment, aiming to catch exceptions related to null values      track of could be helpful. The tool will then automatically
in Javadoc comments. Ratol and Robillard [4] introduced           add the code elements to the project’s exclude list. Another
Fraco, a tool targeting source code comments and identifiers      improvement could be adding a file that defines a list of
renaming. Panthaplackel et al. [5] proposed a model that can      documentation files to exclude, e.g. wiki page that contains
modify natural language comments based on source code             the project’s change log. Expanding the tool to not only work
changes, outperforming existing comment generation models.        on GitHub, but also other version control platforms is another
   Other work related to documentation but not limited to         direction worth exploring. This allows more developers to scan
source code comments include D OC R EF by Zhong and Su [6].       for outdated code element references in their projects.
Combining natural language tools and code analysis tech-
niques to identify discrepancies between source code and                                        R EFERENCES
documentation, D OC R EF was able to detect more than 1000         [1] W. S. Tan, M. Wagner, and C. Treude, “Detecting outdated code
                                                                       element references in software repository documentation,” arXiv preprint
errors in API documentation. Designed to report documen-               arXiv:2212.01479, 2022.
tation changes, AdDoc by Dagenais and Robillard [7] uses           [2] F. Wen, C. Nagy, G. Bavota, and M. Lanza, “A large-scale empirical
traceability links to identify changes to the documentation            study on code-comment inconsistencies,” in Proc. Int’l. Conf. on Pro-
                                                                       gram Comprehension, 2019, pp. 53–64.
that deviate from existing code patterns. Using static program     [3] S. H. Tan, D. Marinov, L. Tan, and G. T. Leavens, “@tcomment:
analysis, Zhou et al. [8] proposed a framework DRONE, that             Testing Javadoc comments to detect comment-code inconsistencies,” in
automatically discovers defects in Java API documentation and          Proc. Int’l. Conf. on Software Testing, Verification and Validation, 2012,
                                                                       pp. 260–269.
generates helpful recommendations. Another work addressing         [4] I. K. Ratol and M. P. Robillard, “Detecting fragile comments,” in
API documentation is FreshDoc by Lee at al. [9]. By using a            Proc. Int’l. Conf. on Automated Software Engineering, 2017, pp. 112–
grammar parser and analysing multiple source code versions,            122.
                                                                   [5] S. Panthaplackel, P. Nie, M. Gligoric, J. J. Li, and R. Mooney, “Learning
FreshDoc can automatically update class, method and field              to update natural language comments based on code changes,” in
names found in the documentation.                                      Proc. Annual Meeting of the Association for Computational Linguistics,
   In contrast to these approaches and to the best of our              2020, pp. 1853–1868.
                                                                   [6] H. Zhong and Z. Su, “Detecting API documentation errors,” in
knowledge, DOCER TOOL is the first tool which attempts to              Proc. Int’l. Conf. on Object Oriented Programming Systems Languages
prevent inconsistent and outdated documentation by alerting            & Applications, 2013, pp. 803–816.
software developers before their documentation becomes out-        [7] B. Dagenais and M. P. Robillard, “Using traceability links to recommend
                                                                       adaptive changes for documentation evolution,” IEEE Transactions on
dated. We accomplish this through a GitHub Action which is             Software Engineering, vol. 40, no. 11, pp. 1126–1146, 2014.
GitHub’s implementation of a software bot [10]. Software bots      [8] Y. Zhou, C. Wang, X. Yan, T. Chen, S. Panichella, and H. C. Gall,
have recently attracted the attention of the software engineer-        “Automatic detection and repair recommendation of directive defects in
                                                                       Java API documentation,” IEEE Transactions on Software Engineering,
ing research community, with a particular focus on code review         vol. 46, no. 9, pp. 1004–1023, 2020.
bots which—similar to DOCER TOOL—comment on pull re-               [9] S. Lee, R. Wu, S.-C. Cheung, and S. Kang, “Automatic detection and
quests. For example, Wessel et al. [11] found that the adoption        update suggestion for outdated API names in documentation,” IEEE
                                                                       Transactions on Software Engineering, 2019.
of code review bots increases the number of monthly merged        [10] C. Lebeuf, M.-A. Storey, and A. Zagalsky, “Software bots,” IEEE
pull requests, decreases monthly non-merged pull requests, and         Software, vol. 35, no. 1, pp. 18–23, 2017.
decreases unnecessary communication among developers. Our         [11] M. Wessel, A. Serebrenik, I. Wiese, I. Steinmacher, and M. A. Gerosa,
                                                                       “Effects of adopting code review bots on pull requests to oss projects,”
goal with DOCER TOOL is to enable code review bots to also             in Proc. Int’l. Conf. on Software Maintenance and Evolution, 2020, pp.
decrease the amount of outdated documentation.                         1–11.
