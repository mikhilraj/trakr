/*
Purpose: The engine error type and its stable code registry.  Product codes are device-local (no
HTTP status). `VALIDATION_FAILED` and `INTERNAL` are the shared generic codes for malformed input
and unexpected local failures.
*/
pub mod engine_error;
