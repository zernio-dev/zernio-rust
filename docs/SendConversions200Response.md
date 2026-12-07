# SendConversions200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform** | Option<**Platform**> |  (enum: metaads, googleads, linkedinads, tiktokads, openaiads, pinterestads, redditads, applovinads, microsoftads, xads, snapchatads, taboolaads, outbrainads, criteoads, spotifyads, quoraads, nextdoorads, adrollads, googleanalytics, klaviyo, attentive, impact, awin, campaignmanager360, tradedeskads, amazonads, hubspot, salesforce, mailchimp, customendpoint) | [optional]
**events_received** | Option<**i32**> | Events accepted by the platform. | [optional]
**events_failed** | Option<**i32**> | Events rejected (see failures). Events the platform refused only for now are queued instead (see `queued`). | [optional]
**events_dropped** | Option<**i32**> | Events not sent because the visitor did not consent (see `consent`). | [optional]
**warnings** | Option<[**Vec<models::SendConversions200ResponseWarningsInner>**](SendConversions200ResponseWarningsInner.md)> | Left out when there is nothing to warn about. `consent_missing`: events whose visitor is in the EEA, UK or Switzerland were not sent because the request carries no consent; send `consent.adUserData` \"GRANTED\" when the visitor agreed to ads (`consent.analyticsStorage` for Google Analytics). | [optional]
**events_queued** | Option<**i32**> | Events the platform refused only for now (rate limit, quota, an outage), which Zernio queued and sends again on its own. Do not resend them: a resend is not sent twice. | [optional]
**queued** | Option<[**Vec<models::SendConversions200ResponseQueuedInner>**](SendConversions200ResponseQueuedInner.md)> | The queued events, with the reason the platform gave for now. Their final outcome shows on `GET /v1/events/{id}`. | [optional]
**drops** | Option<[**Vec<models::ConsentDrop>**](ConsentDrop.md)> |  | [optional]
**failures** | Option<[**Vec<models::SendConversions200ResponseFailuresInner>**](SendConversions200ResponseFailuresInner.md)> |  | [optional]
**trace_id** | Option<**String**> | Platform trace ID for debugging. fbtrace_id for Meta, requestId for Google, request_id for TikTok. Absent for LinkedIn (LinkedIn's conversionEvents endpoint does not surface a trace ID), OpenAI Ads and Reddit (no trace ID surfaced).  | [optional]
**platform_messages** | Option<**Vec<String>**> | Meta only. Meta's `messages` (warnings about the events it accepted), each distinct one once, at most 20. Absent when Meta sent none. | [optional]
**test_code** | Option<**String**> | The test code sent to the platform, as received (from `testCode` or `test_event_code`). `null` when the request carried none, so the events were sent as production events. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


