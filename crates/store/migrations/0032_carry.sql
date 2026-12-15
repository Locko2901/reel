-- A device upload may bring what the clip had in the library on the PC it comes from: its words,
-- its marks and its edits, as JSON kept until the upload becomes a clip. Each edit it brings keeps
-- its id from there, so the same edit sent again is known.
ALTER TABLE device_upload ADD COLUMN carry TEXT;
ALTER TABLE rendition ADD COLUMN carried_from TEXT;
