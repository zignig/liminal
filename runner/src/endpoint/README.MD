# IROH endpoint. 

This is the magic iroh endpoint, that lets everything connect together.

# Complications

Now this is a bit tricky , to offer services to the wash host there needs to be a split between

# LAYOUT

This construct is running [tokio](https://tokio.rs/) as an async runtime. It construct a series of services that all run at the same time.

1. Auth on all incoming connections
1. Use RCAN for all transactions