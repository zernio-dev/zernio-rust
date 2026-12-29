# CreateStandaloneAd201ResponseOneOf

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad** | [**models::SingleAdWithIssues**](SingleAdWithIssues.md) |  | 
**applied_defaults** | Option<[**models::AdAppliedDefaults**](AdAppliedDefaults.md)> |  | [optional]
**message** | Option<**String**> |  | [optional]
**recovered_writes** | Option<[**Vec<models::MetaRecoveredWritesInner>**](MetaRecoveredWritesInner.md)> | Meta only, present only when needed. Every object this request did not get confirmed by its first POST: found by name after Meta lost or failed its answer (`adopted`), or created by a second POST after a Meta 5xx (`repostedAfter`).  A re-POSTed object may have a twin from the first POST that Meta wrote late: check its parent for a duplicate name. Send `retryOnServerError: false` to never re-POST.  | [optional]
**managed_review** | Option<[**models::ManagedAdReview**](ManagedAdReview.md)> |  | [optional]
**warnings** | Option<**Vec<String>**> | Meta, Google Search and TikTok, present only when needed. The create itself succeeded.  - Google Search: a `business_name_not_attached:`, `business_logo_not_attached:` or `business_identity_not_attached:` entry names the `businessName` or `images.logo` left off the new campaign and quotes the reason (Google's refusal, a logo that fails the checks, a name over 25 characters, or a create joining an existing campaign). - `tiktok_daily_budget_is_weekly_average:` (TikTok): Zernio created the request as Smart+, where TikTok can spend up to 125% of the daily budget on one day.  An `activation_failed:` entry means Meta refused the final switch to ACTIVE. The entry names what was kept PAUSED (the ad, plus its ad set or campaign when Meta refused those) and what was switched ACTIVE, and quotes Meta's error and the status calls that switch the PAUSED ones on later.  Meta ads with `translations` and `video.id`: `uploaded_video_refused:` means Meta refused the video, so it is an image ad with `video.thumbnailUrl`. `uploaded_video_unused:` names the media you also sent that took the video's place.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


