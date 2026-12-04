I will check the C API boundary mutant and add a focused regression test.
I will keep production code unchanged and use only the permitted test and report paths.
I will validate the mutant, run the workspace tests, and run the project gate.
The survivor changes the byte-length bound in private check. I will test that helper without making a huge slice.
