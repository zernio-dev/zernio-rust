# ListAdConversionDestinations200ResponseDestinationsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | Identifier. Meta: pixel ID. Google: conversion action resource name. LinkedIn: numeric conversion rule ID. OpenAI Ads: pixel wire id. Reddit: pixel id (`a2_...`). Microsoft Advertising: `accounts/{id}/conversionGoals/{id}` or `accounts/{id}/uetTags/{id}`. X Ads: pixel event id (`tw-...`). Snapchat: Snap Pixel ID (a UUID). Taboola: numeric Account ID. Outbrain: marketer id. Criteo: partner ID.  Spotify Ads: connection ID (a UUID).  Quora Ads: numeric Account ID.  Nextdoor Ads: pixel ID.  AdRoll: Advertisable EID.  Campaign Manager 360: `<floodlightConfigurationId>:<floodlightActivityId>`.  | [optional]
**name** | Option<**String**> |  | [optional]
**r#type** | Option<**String**> | Present when the platform locks event type to the destination (Google conversion actions, LinkedIn conversion rules).  | [optional]
**status** | Option<**Status**> | On Google Ads, `inactive` also marks an action Zernio cannot send to: one that is not enabled, or whose source is not an import of conversions from clicks (`UPLOAD_CLICKS`). (enum: active, inactive) | [optional]
**ad_account_id** | Option<**String**> | Set by adapters whose destinations are scoped to a specific ad account (LinkedIn, Reddit). On LinkedIn, pass it back on subsequent CRUD calls. On Campaign Manager 360, one advertiser of the activity's Floodlight configuration.  | [optional]
**conversion_events** | Option<[**Vec<models::ListAdConversionDestinations200ResponseDestinationsInnerConversionEventsInner>**](ListAdConversionDestinations200ResponseDestinationsInnerConversionEventsInner.md)> | OpenAI Ads only: the conversion event settings wired to this pixel. Pass one's `id`, `eventType` or `name` as `promotedObject.customEventType` on a `goal: conversions` create (POST /v1/ads/create or POST /v1/ads/campaigns) to optimize for it. Without it, the account's most recently created `optimizable` event is used; when none is, the create returns 400.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


