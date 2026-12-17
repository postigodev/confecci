# Confecci v0.1.0 documentation design

The English README should let a new Windows user see the output, generate a safe preview, and decide whether to change the desktop. Keep the candidate on the validation branch without publishing a release or changing main.

## First screen and examples

Show Compact and Balanced side by side as two reduced PNG outputs generated with Confecci from approved personal inputs. Use generic filenames, remove source metadata and omit personal names. Only the two finished previews may enter Git. Keep originals, local settings and photographic previews out of the portable ZIP. Identify the photos as excluded from the code license.

## Reading path

Start with a one-line description, examples and a short PowerShell path from extraction through preview and optional shuffle. Include a source build path while the ZIP is unpublished. Link to setup, advanced TOML reference, architecture and manual checks. Retain measured timings and their scope. Keep license text, contribution instructions and changelog in dedicated files.

## Distribution and verification

License original code under MIT with Piero Postigo as copyright holder. Add Cargo metadata, third-party notices for the locked Windows build and a separate photo rights notice. Include code license and applicable dependency notices in the allowlisted portable package. Retain version 0.1.0, unsigned status and manual release gate. No runtime changes.

Check local links and commands, verify rendered examples, run locked tests and packaging, and inspect the extracted archive, checksum and Git changes for private files. Keep existing user scheduling intact.
