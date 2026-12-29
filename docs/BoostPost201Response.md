# BoostPost201Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad** | Option<[**models::SingleAdWithIssues**](SingleAdWithIssues.md)> |  | [optional]
**message** | Option<**String**> |  | [optional]
**instagram_video_fallback** | Option<[**models::InstagramVideoFallback**](InstagramVideoFallback.md)> |  | [optional]
**recovered_writes** | Option<[**Vec<models::MetaRecoveredWritesInner>**](MetaRecoveredWritesInner.md)> | Meta only, present only when needed. Every object this request did not get confirmed by its first POST: found by name after Meta lost or failed its answer (`adopted`), or created by a second POST after a Meta 5xx (`repostedAfter`).  A re-POSTed object may have a twin from the first POST that Meta wrote late: check its parent for a duplicate name. Send `retryOnServerError: false` to never re-POST.  | [optional]
**managed_review** | Option<[**models::ManagedAdReview**](ManagedAdReview.md)> | Only on an ad account opened with `POST /v1/connect/{platform}/zernio-managed`: the boost is created paused and waits for the Zernio check. The decision arrives as `ad.review.approved` or `ad.review.rejected`. | [optional]
**ignored_fields** | Option<**Vec<String>**> | Top-level request fields this endpoint does not accept. Nothing is applied from them. | [optional]
**warnings** | Option<**Vec<String>**> | Human-readable notes about the boost.  - **With instagramVideoFallback:** one line saying how the Instagram video was boosted. - **`activation_failed:` (Meta):** Meta refused the final switch to ACTIVE of the campaign, ad set or ad this boost created. Nothing was deleted and `message` says not everything is ACTIVE. - **`activation_failed:` content:** names what was kept PAUSED and what was switched ACTIVE, and quotes Meta's error and the status calls that switch the PAUSED ones on later. - **`tiktok_daily_budget_is_weekly_average:`** (TikTok): Zernio created the request as Smart+, where TikTok can spend up to 125% of the daily budget on one day. - **`replayed_paused:`:** a retry without Idempotency-Key inside the 10-minute dedup window found the stored ad PAUSED although it asks for ACTIVE. Carries the same status calls. - **`Ignored fields`:** names the request fields this endpoint does not accept, listed in `ignoredFields`.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


