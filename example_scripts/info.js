const args = process.argv.slice(2);
console.log("--- Node.js Info Script ---");
console.log("Time:", new Date().toISOString());
if (args.length > 0) {
    console.log("Arguments received:", args.join(", "));
} else {
    console.log("No arguments provided.");
}
