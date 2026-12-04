I will read the plan and XLL code before I change the allowed files.
I will add a harness check first so a missing document fails.
I will write the XLL guide and add its README link.
I will check a changed example line and run the project gate.
The gate already builds and runs the XLL harness. I added the document check before writing the guide; it checks the 27 table rows and four exported UDF results.
The first gate stopped at the lint exception baseline. I removed the added exception and am checking the C lint before the first Wine run.
