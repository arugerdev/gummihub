-- The game that each publication is for. Until now there was only one.
ALTER TABLE publication ADD COLUMN game TEXT NOT NULL DEFAULT 'kh3';
