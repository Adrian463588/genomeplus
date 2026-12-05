# B1 breeding metadata exchange

On Precision breeding → Germplasm & trials, open **Import breeding bundle** and choose a GenomePlus BrAPI-profile JSON file from the native picker. The selected project receives accessions, trials and observations in one transaction. Keep existing identifiers and rows, preserve repeated observations and treat an identical reimport as a no-op.

Preserve trial metadata, observation links, units, missingness, replicate and provenance fields. Accept the previous GenomePlus export shape and its accession-code references. Reject malformed values and unbound trial references before inserting records. Cap imports at 32 MiB and 50,000 records. The local JSON bundle is a GenomePlus exchange profile based on BrAPI 2.1 fields.

Use the current panel, focus, status and button tokens. Put the file chooser in an optional disclosure next to the existing CSV imports. Show the real operation while reading a file, return focus after dismissal, report new records on success, and retain a clear retry path on error. The feature works offline and in an empty project.

Acceptance uses a project-to-project export/import and reopen, including duplicate and invalid input checks. Exercise the desktop exchange on the existing CIMMYT wheat and coffee demonstration files.
