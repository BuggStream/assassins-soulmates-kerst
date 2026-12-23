-- Without these, deleting a game reads whole tables again for every player and
-- mission in it, and nobody else can use the database in the meantime.
CREATE INDEX missions_target ON missions (target_id);
CREATE INDEX missions_created_by ON missions (created_by);
CREATE INDEX assignments_holder ON assignments (holder_id);
CREATE INDEX assignments_target ON assignments (target_id);
CREATE INDEX assignments_initial_mission ON assignments (initial_mission_id);
CREATE INDEX assignments_mission ON assignments (mission_id);
CREATE INDEX swaps_assignment ON swaps (assignment_id);
CREATE INDEX swaps_old_mission ON swaps (old_mission_id);
CREATE INDEX swaps_new_mission ON swaps (new_mission_id);
CREATE INDEX swaps_swapped_by ON swaps (swapped_by);
CREATE INDEX eliminations_victim ON eliminations (victim_id);
CREATE INDEX eliminations_killer ON eliminations (killer_id);
CREATE INDEX eliminations_reported_by ON eliminations (reported_by);
