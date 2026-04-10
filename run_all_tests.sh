#!/bin/bash

# Ensure we exit on first command failure (optional, but good for noticing compiler bugs quickly)
set -e

# Make sure the runtime directory is structured correctly
# (You may need to compile the compiler itself first with `cargo build`)

echo "Building the compiler..."
cargo build

echo "-----------------------------------"
echo "Running all .snek tests..."
echo "-----------------------------------"

# Loop through every single .snek file in the test directory
for snek_file in test/*.snek; do
    # Extract the base filename without the extension, e.g., test/func_factorial
    base_name="${snek_file%.snek}"
    
    echo "==================================="
    echo "Testing: $snek_file"
    echo "==================================="
    
    # Run the Makefile logic to compile this specific test
    make "${base_name}.run"
    
    # If compilation succeeded, execute the binary output
    if [ -f "${base_name}.run" ]; then
        echo "--> Output:"
        
        # Check if there's a specific arguments file for this test
        if [ -f "${base_name}.args" ]; then
            # Read the argument from the file and run
            TEST_ARG=$(cat "${base_name}.args")
            ./"${base_name}.run" $TEST_ARG || echo "--> (Program exited with an error code)"
        else
            # Run without explicit arguments (the `start.rs` defaults to 'false'/'1' if blank, 
            # or you can just add a default number like 42 below by changing the line to: ./"${base_name}.run" 42)
            ./"${base_name}.run" || echo "--> (Program exited with an error code)"
        fi
    else
        echo "--> Failed to compile!"
    fi
    echo ""
done

echo "Done running all tests!"
