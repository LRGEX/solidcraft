APPROVE — Documentation scope satisfied. No implementation changes.

For M0-04, distinguish asynchronous Save All adoption through `adopt_saved_metadata()` at `save_job.rs:753` from synchronous Save All posting at line 1008. Include the closed-tab path at line 374 in observer coverage.

Verify exactly-once notification without subscribers, zero notifications on failure, and unchanged local save behavior.
