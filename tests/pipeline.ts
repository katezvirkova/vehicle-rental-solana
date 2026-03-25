/**
 * Sequential test runner for the vehicle rental program.
 * Run with: anchor test --skip-local-validator
 */

// Config suite
import "./cases/config/initialize.test";

// Rental payment suite
import "./cases/rental/rental-lifecycle.test";
