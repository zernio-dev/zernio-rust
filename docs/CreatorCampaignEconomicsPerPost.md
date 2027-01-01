# CreatorCampaignEconomicsPerPost

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**count_pin_impressions** | Option<**bool**> | Count image and carousel pin impressions at the video view rate. Applies to view CPM, post bonuses and pool shares. Defaults to false. | [optional]
**r#type** | **Type** |  (enum: per_post) | 
**per_approved_post_cents** | **i32** | Base pay per approved post in cents. May be 0 when `viewBonuses` is set (view-bonus-only per-post campaign). | 
**max_posts_per_participant** | Option<**i32**> | The most posts per participant that earn `perApprovedPostCents`. Posts past it can still be approved: they earn no base pay, but still earn view bonuses. | [optional]
**max_posts_period** | Option<**MaxPostsPeriod**> | What `maxPostsPerParticipant` counts over. `campaign` (the default when left out) counts every approved post of the participant.  `week` counts approved posts published in the same Monday-to-Sunday UTC week, by publish time (submission time when the platform reports none). It needs `maxPostsPerParticipant`.  (enum: campaign, week) | [optional]
**view_bonuses** | Option<[**models::CreatorCampaignViewBonuses**](CreatorCampaignViewBonuses.md)> |  | [optional]
**budget_cents** | **i32** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


