#!/usr/bin/env node

import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import process from "node:process";

const officialUrl = "https://github.com/rommapp/romm.git";
const tag = process.argv[2];

function fail(message) {
	console.error(message);
	process.exit(1);
}

function captureGit(args) {
	return execFileSync("git", args, {
		encoding: "utf8",
		stdio: ["ignore", "pipe", "inherit"],
	}).trim();
}

function runGit(args) {
	execFileSync("git", args, { stdio: "inherit" });
}

if (!tag || !/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(tag)) {
	fail("Usage: npm run romm:release-branch -- <stable-release-tag>");
}

const root = captureGit(["rev-parse", "--show-toplevel"]);
const rommPath = resolve(root, "romm");
const submoduleRoot = captureGit(["-C", rommPath, "rev-parse", "--show-toplevel"]);

if (submoduleRoot !== rommPath) {
	fail(`Expected an initialized Romm submodule at ${rommPath}`);
}

const submoduleChanges = captureGit(["-C", rommPath, "status", "--porcelain"]);
if (submoduleChanges) {
	fail("The Romm submodule has uncommitted changes. Commit or stash them before switching.");
}

const branchName = `rommate/romm-${tag}`;
const localBranches = captureGit([
	"-C",
	rommPath,
	"branch",
	"--format=%(refname:short)",
]).split("\n");

if (localBranches.includes(branchName)) {
	fail(`Branch ${branchName} already exists. Inspect or choose another release branch.`);
}

const remotes = captureGit(["-C", rommPath, "remote"]).split("\n");
if (!remotes.includes("upstream")) {
	runGit(["-C", rommPath, "remote", "add", "upstream", officialUrl]);
}

const upstreamUrl = captureGit(["-C", rommPath, "remote", "get-url", "upstream"])
	.replace(/^git@github\.com:/, "https://github.com/")
	.replace(/^ssh:\/\/git@github\.com\//, "https://github.com/")
	.replace(/\.git$/, "")
	.replace(/\/$/, "")
	.toLowerCase();
if (upstreamUrl !== "https://github.com/rommapp/romm") {
	fail(`The Romm upstream remote is not the official repository: ${upstreamUrl}`);
}

runGit([
	"-C",
	rommPath,
	"fetch",
	"upstream",
	`refs/tags/${tag}:refs/tags/${tag}`,
]);
runGit(["-C", rommPath, "switch", "--create", branchName, tag]);

console.log(`Created ${branchName} at Romm release ${tag}.`);
console.log("Review and port any Rommate-specific changes before updating the parent submodule pin.");
