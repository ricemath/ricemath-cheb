I will inspect the current package and gate changes against the declared base.
I will focus on the unpacked crate resolution failure from the review.
I will keep the fix inside the task paths and run targeted checks only.
The gate already passes an absolute path override to package and unpacked test commands.
I will reproduce Cargo resolution with the current command syntax and inspect the packed manifest.
