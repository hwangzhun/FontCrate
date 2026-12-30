INSERT INTO tags(name) SELECT name FROM collections WHERE 1 ON CONFLICT(name) DO NOTHING;
INSERT INTO face_tags(face_id,tag_id)
  SELECT cf.face_id,t.id FROM collection_faces cf
  JOIN collections c ON c.id=cf.collection_id JOIN tags t ON t.name=c.name COLLATE NOCASE
  WHERE 1 ON CONFLICT(face_id,tag_id) DO NOTHING;
DROP TABLE collection_faces;
DROP TABLE collections;
PRAGMA user_version=2;
