# CreatorCampaignCapsInput

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**max_participants** | Option<**i32**> | Invites and joins past this count answer 403. | [optional]
**max_submissions_per_participant_per_day** | Option<**i32**> | Posts one participant can submit to this campaign per UTC day, counting every submission whatever its status. The next submit that day answers 409 invalid_resource_state. | [optional]
**max_accounts_per_participant** | Option<**i32**> | Accounts a participant can use in this campaign. Connecting a new account past it answers 400; only the first accounts connected, up to this count, can submit posts. | [optional]
**max_x_read_spend_cents** | Option<**i32**> | X campaigns only: what tracking X posts may cost in X reads, in cents. Unset means 5000 ($50).  X bills one read per tracked post per UTC day, and you pay it at cost through usage-based billing.  When it is spent, open X posts stop counting views and are flagged `x_read_cap`, and new X posts answer 409.  | [optional]
**authenticity_threshold** | Option<**f64**> | A submission whose authenticity score falls below this is flagged `low_authenticity`. It is never rejected automatically. Defaults to 40 on create, whether `caps` is left out or sent without it. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


