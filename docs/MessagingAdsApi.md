# \MessagingAdsApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_call_ad**](MessagingAdsApi.md#create_call_ad) | **POST** /v1/ads/call | Create Click-to-Call ad
[**create_ctwa_ad**](MessagingAdsApi.md#create_ctwa_ad) | **POST** /v1/ads/ctwa | Create CTWA ad (deprecated)
[**create_messaging_ad**](MessagingAdsApi.md#create_messaging_ad) | **POST** /v1/ads/messaging | Create messaging ad
[**list_ad_presets**](MessagingAdsApi.md#list_ad_presets) | **GET** /v1/ads/presets | List ad presets



## create_call_ad

> models::AdValidationResult create_call_ad(create_call_ad_request, idempotency_key)
Create Click-to-Call ad

Creates a Meta ad with a Call Now button that dials your phone number, optimized for quality calls.  Same shape and flow as POST /v1/ads/ctwa, but the CTA is CALL_NOW dialing `phoneNumber` via a tel: link. Supports the same single-creative and multi-creative shapes as CTWA.  - The ad set is destination_type PHONE_CALL optimizing QUALITY_CALL. - The campaign objective defaults to OUTCOME_LEADS.  ### Idempotency  This endpoint is not idempotent at the platform level: a blind retry creates a second campaign/ad set/ad. Send an `Idempotency-Key` header to make retries safe.  The first request with a given key creates the ad and we store the response. A retry with the same key replays that exact response (with `Idempotent-Replayed: true`) instead of creating duplicates.  - Reusing a key with a different body returns 422. - A key whose first request is still in flight returns 409 (retry after a short backoff). - If the first request is cut off mid-create (for example by a function timeout), its key can stay in progress and keep returning 409 until it expires. Use a new key to retry sooner, after checking whether the ad was created.  Keys are scoped to your credential and expire after 24h. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_call_ad_request** | [**CreateCallAdRequest**](CreateCallAdRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::AdValidationResult**](AdValidationResult.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ctwa_ad

> models::AdValidationResult create_ctwa_ad(ctwa_ad_request_body, idempotency_key)
Create CTWA ad (deprecated)

Deprecated: use POST /v1/ads/messaging with `destination: whatsapp`. This endpoint stays available for back-compat; no removal planned.  Creates one or more Click-to-WhatsApp (CTWA) ads on Meta under a single campaign and ad set. When tapped, each ad opens a WhatsApp conversation with the business attached to the supplied Facebook Page.  The full hierarchy (campaign, ad set, creative(s), ad(s)) is created and activated in one call. The CTA is locked to WHATSAPP_MESSAGE and the destination is hard-coded to api.whatsapp.com/send. Meta resolves the actual WhatsApp number from the Page-to-WA pairing configured in Page settings or Business Manager.  ### Request shapes  Two mutually exclusive shapes:  - **Single-creative**: supply top-level `headline`, `body`, and one of `imageUrl` / `video`, or a `platformPostId` / `objectStoryId` reference. Creates 1 campaign + 1 ad set + 1 ad. - **Multi-creative**: supply a `creatives[]` array with N entries (each carrying fresh media and copy or an existing post reference). Creates 1 campaign + 1 ad set + N ads sharing budget and targeting.  Multi-creative lets Meta A/B the creatives inside a single auction instead of fragmenting budget across N parallel campaigns. It is recommended when launching multiple creative variants for the same campaign.  Existing posts and reels are supported through `platformPostId` (alias `existingPostId`) or `objectStoryId`, either per creative or at the top level. Omit fresh media and copy for that creative.  Optional `whatsappPhoneNumber` selects a number already paired with the Page (WhatsApp destination only).  ### Attach shape  Send `adSetId` (with either creative shape) to add the ads to an EXISTING messaging ad set instead of building a campaign. The ad set keeps its learning phase, which makes this the way to refresh a CTWA creative without resetting delivery.  The ad set then owns budget, targeting and schedule. So `budgetAmount`, `budgetType`, `endDate`, `objective`, `countries`, `interests` and `audienceId` are rejected with a 400 alongside it rather than silently dropped.  The target ad set's `destination_type` must match the ad's destination (a WhatsApp ad needs a `WHATSAPP` ad set). Otherwise Meta would accept an ad that never delivers.  ### Prerequisites  Enforced by Meta and surfaced as platform_error on failure:  - The Facebook Page must be paired with a verified WhatsApp Business number. - The WhatsApp Business Account must be business-verified. - The Meta access token must carry ads_management.  ### WhatsApp number prerequisite  Link the WhatsApp number to the Facebook Page used for the ad before creating it: Meta checks the pairing at creation. Link it from either:  - the WhatsApp Business app (Settings > Business tools > Facebook & Instagram); - the Page settings (Linked accounts > WhatsApp).  Linking does not affect the number's WhatsApp connection in Zernio (Cloud API or coexistence), so no reconnect or re-sync is needed.  If Meta creates a new ad set without the requested `whatsappPhoneNumber`, the 201 response carries a `warnings` entry. This can happen even when the number is linked (Meta can drop a Page's second linked number).  ### Idempotency  This endpoint is not idempotent at the platform level: a blind retry creates a second campaign/ad set/ad. Send an `Idempotency-Key` header to make retries safe.  - The first request with a given key creates the ad and we store the response. - A retry with the same key replays that exact response (with `Idempotent-Replayed: true`) instead of creating duplicates. - Reusing a key with a different body returns 422. - A key whose first request is still in flight returns 409 (retry after a short backoff). - If the first request is cut off mid-create (for example by a function timeout), its key can stay in progress and keep returning 409 until it expires. Use a new key to retry sooner, after checking whether the ad was created. - Keys are scoped to your credential and expire after 24h. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ctwa_ad_request_body** | [**CtwaAdRequestBody**](CtwaAdRequestBody.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::AdValidationResult**](AdValidationResult.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_messaging_ad

> models::InlineObject1 create_messaging_ad(create_messaging_ad_request, idempotency_key)
Create messaging ad

Creates a Meta ad that opens a chat with you on WhatsApp, Messenger or Instagram Direct when someone taps it: a Click-to-Message ad (Click-to-WhatsApp, Click-to-Messenger, Click-to-Instagram Direct).  ### Destinations  `destination` selects where the tapped ad opens a conversation:  - WhatsApp - the Page's Messenger inbox - the linked Instagram account's Direct inbox  `destinations` puts two or three of them on one ad set and lets Meta pick the app per viewer.  The ad set is created with the matching destination_type and CONVERSATIONS optimization by default (see `optimizationGoal` for LEAD_GENERATION). The campaign objective defaults to OUTCOME_ENGAGEMENT (OUTCOME_LEADS with LEAD_GENERATION).  This endpoint supersedes POST /v1/ads/ctwa (deprecated, equivalent to `destination: whatsapp`).  ### Click-to-WhatsApp preset  `preset: click_to_whatsapp` is the preset the dashboard offers first when GET /v1/ads/presets lists it for the ad account and Page:  - `destination` defaults to `whatsapp` and `optimizationGoal` to `CONVERSATIONS` (another destination, `destinations`, `LEAD_GENERATION` or `adSetId` is a 400). - `whatsappPhoneNumber` defaults to your connected WhatsApp number linked to the Page, else one in the same Business Manager. Without one, Meta uses the Page's own pairing. - `welcomeMessage` defaults to a greeting and a prefilled first message, on every creative that does not send its own.  ### Creatives and connections  Supports single-creative and multi-creative shapes.  - Existing posts and reels are supported through `platformPostId` (alias `existingPostId`) or `objectStoryId`, either per creative or at the top level. Omit fresh media and copy for that creative. - Optional `whatsappPhoneNumber` selects a number already paired with the Page (WhatsApp destination only). - `accountId` is a Facebook, Instagram or Meta ads (business login) connection. - `pageId` picks the Page when that connection was granted several.  ### Required fields per shape  A missing one is a 400 naming it in `param`.  - Always `accountId`, `adAccountId`, `name`, and exactly one of `destination` / `destinations` (or `preset`, which implies `destination: whatsapp`). - `budgetAmount` and `budgetType` unless `adSetId` or `existingCampaignId` is set, plus `endDate` for a lifetime budget. - Single image or video: `headline`, `body`, and exactly one of `imageUrl` / `video`. With `placementAssets`, `headline` and `body` only (the media comes from `placementAssets`). - `carouselCards`: `body` and the 2-10 cards; `headline` is optional, `imageUrl` / `video` / top-level `description` are a 400. - Existing post (`platformPostId` or `objectStoryId`): no copy or media fields. - `creatives[]`: the same rules per entry, with no top-level creative fields. - `welcomeMessage`, when sent: `text` plus exactly one of `prefillText` / `quickReplies`.  ### WhatsApp number prerequisite  For the WhatsApp destination, link the WhatsApp number to the Facebook Page used for the ad before creating it: Meta checks the pairing at creation. Link it from either:  - the WhatsApp Business app (Settings > Business tools > Facebook & Instagram) - the Page settings (Linked accounts > WhatsApp)  Linking does not affect the number's WhatsApp connection in Zernio (Cloud API or coexistence), so no reconnect or re-sync is needed.  If Meta creates a new ad set without the requested `whatsappPhoneNumber`, the 201 response carries a `warnings` entry. This can happen even when the number is linked (Meta can drop a Page's second linked number).  A field this endpoint does not accept (for example `bodies` or `headlines` arrays) does not fail the request: the response lists it in `ignoredFields`, with a `warnings` entry, and nothing is applied from it.  ### Idempotency  This endpoint is not idempotent at the platform level: a blind retry creates a second campaign/ad set/ad. Send an `Idempotency-Key` header to make retries safe.  The first request with a given key creates the ad and we store the response. A retry with the same key replays that exact response (with `Idempotent-Replayed: true`) instead of creating duplicates.  - Reusing a key with a different body returns 422. - A key whose first request is still in flight returns 409 (retry after a short backoff). - If the first request is cut off mid-create (for example by a function timeout), its key can stay in progress and keep returning 409 until it expires. Use a new key to retry sooner, after checking whether the ad was created.  Keys are scoped to your credential and expire after 24h. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_messaging_ad_request** | [**CreateMessagingAdRequest**](CreateMessagingAdRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::InlineObject1**](inline_object_1.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_presets

> models::ListAdPresets200Response list_ad_presets(account_id, ad_account_id, page_id)
List ad presets

Lists the presets a Meta ad account and Facebook Page can run, in the order the dashboard offers them. Empty when none applies.  Today the one preset is `click_to_whatsapp`. It is listed when the workspace has a connected WhatsApp number that is linked to the Page. `linkedBy` says which way it matched.  When Meta does not show the Page's number, a number whose WhatsApp Business Account belongs to the Business Manager of the ad account or the Page counts too.  Send the preset to POST /v1/ads/messaging as `preset: click_to_whatsapp`, with fresh media or a `platformPostId` to boost a post. The response carries the values the preset applies, so you can show or change them first.  A workspace without a connected WhatsApp number gets an empty list without any call to Meta. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | A Facebook, Instagram or Meta ads (business login) connection. | [required] |
**ad_account_id** | **String** | Meta ad account id, with the act_ prefix. | [required] |
**page_id** | Option<**String**> | The Facebook Page when the connection was granted several. Defaults to the Page bound to the connection. |  |

### Return type

[**models::ListAdPresets200Response**](listAdPresets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

