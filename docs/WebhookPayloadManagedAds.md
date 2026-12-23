# WebhookPayloadManagedAds

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Stable webhook event ID: the dedupe key, also sent as the X-Zernio-Event-Id header. It follows the entity and the state the event reports, so the same state is never sent under two ids. | 
**profiles** | Option<[**Vec<models::WebhookProfilesInner>**](WebhookProfilesInner.md)> | The profiles this event belongs to, each with the externalId you set on it (null when none is set). Use it to route the event to your tenant without storing Zernio profile ids.  Present on every event tied to a profile, absent on events that belong to none. Events spanning several profiles (a post published to accounts of different profiles) list each once.  | [optional]
**test** | Option<**bool**> | Always true when present: only a sample sent by POST /v1/webhooks/test with an event carries it. Real deliveries never do. | [optional]
**event** | **Event** |  (enum: managed_ads.application.submitted, managed_ads.application.needs_info, managed_ads.application.approved, managed_ads.application.rejected, managed_ads.account.opened, managed_ads.account.ready, managed_ads.account.paused, managed_ads.account.resumed, managed_ads.verification.action_needed, managed_ads.verification.verified, managed_ads.balance.low, managed_ads.ad.review) | 
**workspace_id** | **String** |  | 
**enrollment_id** | Option<**String**> | The business's application (enrollment) for ad accounts by Zernio. A workspace can hold several businesses. | 
**managed_ad_account_id** | Option<**String**> | The ad account by Zernio. Null for application and balance events. | 
**platform** | Option<**Platform**> |  (enum: googleads, metaads, ) | 
**platform_ad_account_id** | Option<**String**> | The ad account's id at Google (customer id) or Meta (`act_` id). | 
**account_id** | Option<**String**> | The connected Zernio ads account, once the ad account is connected. | 
**profile_id** | Option<**String**> |  | 
**reason** | **String** | What happened and what to do, in a sentence for people. | 
**application** | Option<[**models::WebhookPayloadManagedAdsApplication**](WebhookPayloadManagedAdsApplication.md)> |  | [optional]
**account** | Option<[**models::WebhookPayloadManagedAdsAccount**](WebhookPayloadManagedAdsAccount.md)> |  | [optional]
**pause_reason** | Option<**PauseReason**> | managed_ads.account.paused only. (enum: balance, cap, instant_ramp, fleet_limit, guard, policy, customer, suspended) | [optional]
**pause_reasons** | Option<**Vec<PauseReasons>**> | managed_ads.account.paused only: every reason that applied. (enum: balance, cap, instant_ramp, fleet_limit, guard, policy, customer, suspended) | [optional]
**resumed_from** | Option<**ResumedFrom**> | managed_ads.account.resumed only. (enum: balance, cap, instant_ramp, fleet_limit, guard, policy, customer, suspended) | [optional]
**verification** | Option<[**models::WebhookPayloadManagedAdsVerification**](WebhookPayloadManagedAdsVerification.md)> |  | [optional]
**balance** | Option<[**models::WebhookPayloadManagedAdsBalance**](WebhookPayloadManagedAdsBalance.md)> |  | [optional]
**funding_url** | Option<**String**> | managed_ads.balance.low only: where to add funds. | [optional]
**ad** | Option<[**models::WebhookPayloadManagedAdsAd**](WebhookPayloadManagedAdsAd.md)> |  | [optional]
**review** | Option<[**models::WebhookPayloadManagedAdsReview**](WebhookPayloadManagedAdsReview.md)> |  | [optional]
**timestamp** | **String** | UTC time at which Zernio generated this event (set once when the event payload is built, before delivery is queued). Retries and redeliveries keep the original value, so it reflects the event, not the delivery attempt. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


