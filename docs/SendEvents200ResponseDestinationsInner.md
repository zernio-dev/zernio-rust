# SendEvents200ResponseDestinationsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | Option<**String**> |  | [optional]
**destination_id** | Option<**String**> |  | [optional]
**platform** | Option<**Platform**> |  (enum: metaads, googleads, linkedinads, tiktokads, openaiads, pinterestads, redditads, applovinads, microsoftads, xads, snapchatads, taboolaads, outbrainads, criteoads, spotifyads, quoraads, nextdoorads, adrollads, googleanalytics, klaviyo, attentive, impact, awin, campaignmanager360, tradedeskads, amazonads, hubspot, salesforce, mailchimp, customendpoint) | [optional]
**events_sent** | Option<**i32**> | Events the platform accepted. | [optional]
**events_failed** | Option<**i32**> |  | [optional]
**events_dropped** | Option<**i32**> | Events this destination did not get because the visitor did not consent (see Consent above). | [optional]
**drops** | Option<[**Vec<models::ConsentDrop>**](ConsentDrop.md)> |  | [optional]
**events_skipped** | Option<**i32**> | Events not sent to this destination: already accepted (same eventId and eventName within 48 hours), being sent by another request, or repeated earlier in this request. With `testCode`, also those of a platform without a test mode (`TEST_MODE_UNSUPPORTED`). | [optional]
**skipped** | Option<[**Vec<models::SendEvents200ResponseDestinationsInnerSkippedInner>**](SendEvents200ResponseDestinationsInnerSkippedInner.md)> |  | [optional]
**failures** | Option<[**Vec<models::SendEvents200ResponseDestinationsInnerFailuresInner>**](SendEvents200ResponseDestinationsInnerFailuresInner.md)> |  | [optional]
**retrying_event_ids** | Option<**Vec<String>**> | Events refused only for now that were queued again on their own; their outcome shows on GET /v1/events/{eventId}. | [optional]
**processing_requests** | Option<[**Vec<models::SendEvents200ResponseDestinationsInnerProcessingRequestsInner>**](SendEvents200ResponseDestinationsInnerProcessingRequestsInner.md)> | Google Ads only: requests Google accepted to process later, with the events of each. Their final outcome shows on GET /v1/events/{eventId}. | [optional]
**error** | Option<**String**> | Set when the destination could not be reached at all (account disconnected, unsupported platform, platform error). | [optional]
**retrying** | Option<**bool**> | The destination failed for now (platform error, timeout, rate limit) and the send is queued for retries; its outcome shows on GET /v1/events/{eventId}. | [optional]
**trace_id** | Option<**String**> | The platform trace ID of the send (Meta `fbtrace_id`, Google `requestId`, TikTok `request_id`), to quote to the platform support. Absent when the platform returns none. | [optional]
**platform_messages** | Option<**Vec<String>**> | Meta's `messages` (warnings about the events it accepted), each distinct one once, at most 20. Absent when the platform sent none. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


