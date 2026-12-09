# CommentAutomationAudience

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**follower_status** | Option<**FollowerStatus**> |  (enum: any, follower, non_follower) | [optional][default to Any]
**min_follower_count** | Option<**i32**> | Skip commenters with fewer followers than this. Omit for no size rule. | [optional]
**when_unknown** | Option<**WhenUnknown**> | What to do when Instagram will not reveal the follow relationship.  - `send` (default): deliver the DM anyway (fails open). - `skip`: stay silent. - `verify`: send `followGate.message` with a confirm button. Tapping it is a message, which grants consent, so the re-check on the tap resolves and the real DM (or `followGate.notFollowingMessage`) follows automatically.  With `verify`, the tap re-checks the follow relationship live, with no cached answer. A known non-follower gets `followGate.notFollowingMessage`, never the DM. If Instagram still will not reveal the relationship on the tap, or the lookup fails, the DM is delivered (fails open).  (enum: send, skip, verify) | [optional][default to Send]
**tap_to_unlock** | Option<**bool**> | Instagram only. Send `followGate.message` with its button to EVERY commenter and deliver the real DM when they tap it, with no follow check at any point.  Cannot be combined with a `followerStatus` other than `any` or with `minFollowerCount` (400); `whenUnknown` is ignored. A PATCH that sends `audience` without this field clears it.  | [optional][default to false]
**gate_everyone** | Option<**bool**> | Instagram only. Send the follow gate DM (`followGate.message` with its confirm button) to commenters already known to follow too, instead of the real DM.  The tap re-checks the follow relationship live, as it does for unknown commenters, and delivers the real DM to a follower. A known non-follower still gets `followGate.notFollowingMessage` when set, and nothing otherwise.  Needs `followerStatus: follower` and `whenUnknown: verify`, and cannot be combined with `tapToUnlock` (400). A PATCH that sends `audience` without this field clears it.  | [optional][default to false]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


