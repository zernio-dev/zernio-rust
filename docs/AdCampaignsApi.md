# \AdCampaignsApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**add_ad_keywords**](AdCampaignsApi.md#add_ad_keywords) | **POST** /v1/ads/keywords | Add Search ad-group keywords
[**apply_google_recommendations**](AdCampaignsApi.md#apply_google_recommendations) | **POST** /v1/ads/recommendations/apply | Apply Google Ads recommendations
[**attach_ad_group_assets**](AdCampaignsApi.md#attach_ad_group_assets) | **POST** /v1/ads/ad-sets/{adSetId}/assets | Attach ad-group assets
[**attach_campaign_assets**](AdCampaignsApi.md#attach_campaign_assets) | **POST** /v1/ads/campaigns/{campaignId}/assets | Attach campaign assets
[**boost_post**](AdCampaignsApi.md#boost_post) | **POST** /v1/ads/boost | Boost post as ad
[**bulk_update_ad_campaign_status**](AdCampaignsApi.md#bulk_update_ad_campaign_status) | **POST** /v1/ads/campaigns/bulk-status | Pause or resume many campaigns
[**create_ad_campaign**](AdCampaignsApi.md#create_ad_campaign) | **POST** /v1/ads/campaigns | Create a standalone campaign
[**create_ad_set**](AdCampaignsApi.md#create_ad_set) | **POST** /v1/ads/ad-sets | Create a standalone ad group
[**create_bid_strategy**](AdCampaignsApi.md#create_bid_strategy) | **POST** /v1/ads/bid-strategies | Create portfolio bid strategy
[**create_google_asset_group**](AdCampaignsApi.md#create_google_asset_group) | **POST** /v1/ads/campaigns/{campaignId}/asset-groups | Create a Performance Max asset group
[**create_shared_budget**](AdCampaignsApi.md#create_shared_budget) | **POST** /v1/ads/shared-budgets | Create a shared budget
[**create_standalone_ad**](AdCampaignsApi.md#create_standalone_ad) | **POST** /v1/ads/create | Create standalone ad
[**delete_ad**](AdCampaignsApi.md#delete_ad) | **DELETE** /v1/ads/{adId} | Cancel an ad
[**delete_ad_campaign**](AdCampaignsApi.md#delete_ad_campaign) | **DELETE** /v1/ads/campaigns/{campaignId} | Delete a campaign
[**delete_ad_set**](AdCampaignsApi.md#delete_ad_set) | **DELETE** /v1/ads/ad-sets/{adSetId} | Delete an ad set
[**dismiss_ads_alert**](AdCampaignsApi.md#dismiss_ads_alert) | **POST** /v1/ads/alerts/{alertId}/dismiss | Dismiss an ads alert
[**dismiss_google_recommendations**](AdCampaignsApi.md#dismiss_google_recommendations) | **POST** /v1/ads/recommendations/dismiss | Dismiss Google Ads recommendations
[**duplicate_ad**](AdCampaignsApi.md#duplicate_ad) | **POST** /v1/ads/{adId}/duplicate | Duplicate an ad
[**duplicate_ad_campaign**](AdCampaignsApi.md#duplicate_ad_campaign) | **POST** /v1/ads/campaigns/{campaignId}/duplicate | Duplicate a campaign
[**duplicate_ad_set**](AdCampaignsApi.md#duplicate_ad_set) | **POST** /v1/ads/ad-sets/{adSetId}/duplicate | Duplicate an ad set
[**edit_campaign_negative_keyword_lists**](AdCampaignsApi.md#edit_campaign_negative_keyword_lists) | **PATCH** /v1/ads/campaigns/{campaignId}/negative-keyword-lists | Attach or detach campaign negative lists
[**edit_campaign_negative_keywords**](AdCampaignsApi.md#edit_campaign_negative_keywords) | **PATCH** /v1/ads/campaigns/{campaignId}/negative-keywords | Add or remove campaign-level negative keywords
[**edit_google_asset_group_assets**](AdCampaignsApi.md#edit_google_asset_group_assets) | **POST** /v1/ads/campaigns/{campaignId}/asset-groups/{assetGroupId}/assets | Link or unlink asset group assets
[**get_ad**](AdCampaignsApi.md#get_ad) | **GET** /v1/ads/{adId} | Get ad details
[**get_ad_campaign_details**](AdCampaignsApi.md#get_ad_campaign_details) | **GET** /v1/ads/campaigns/{campaignId} | Get live campaign details
[**get_ad_review**](AdCampaignsApi.md#get_ad_review) | **GET** /v1/ads/{adId}/review | Read the platform's review verdict for an ad
[**get_ad_set_details**](AdCampaignsApi.md#get_ad_set_details) | **GET** /v1/ads/ad-sets/{adSetId} | Get live ad-set details
[**get_ad_set_targeting**](AdCampaignsApi.md#get_ad_set_targeting) | **GET** /v1/ads/ad-sets/{adSetId}/targeting | Read an ad group's targeting and schedule
[**get_ad_tree**](AdCampaignsApi.md#get_ad_tree) | **GET** /v1/ads/tree | Get campaign tree
[**get_ads_timeline**](AdCampaignsApi.md#get_ads_timeline) | **GET** /v1/ads/timeline | Get daily account metrics
[**get_campaign_ad_schedule**](AdCampaignsApi.md#get_campaign_ad_schedule) | **GET** /v1/ads/campaigns/{campaignId}/ad-schedule | Read a campaign's ad schedule (dayparting)
[**get_campaign_bidding**](AdCampaignsApi.md#get_campaign_bidding) | **GET** /v1/ads/campaigns/{campaignId}/bidding | Read a campaign's current bidding
[**get_campaign_conversion_goals**](AdCampaignsApi.md#get_campaign_conversion_goals) | **GET** /v1/ads/campaigns/{campaignId}/conversion-goals | Get campaign conversion goals
[**get_campaign_targeting**](AdCampaignsApi.md#get_campaign_targeting) | **GET** /v1/ads/campaigns/{campaignId}/targeting | Read a Google campaign's device, location, excluded location, language, and user list targeting
[**get_google_asset_group**](AdCampaignsApi.md#get_google_asset_group) | **GET** /v1/ads/campaigns/{campaignId}/asset-groups/{assetGroupId} | Get a Performance Max asset group
[**get_tik_tok_smart_plus_ad_review**](AdCampaignsApi.md#get_tik_tok_smart_plus_ad_review) | **GET** /v1/ads/{adId}/tiktok-smart-plus-review | Review status of each creative in a TikTok Smart+ ad
[**list_ad_campaigns**](AdCampaignsApi.md#list_ad_campaigns) | **GET** /v1/ads/campaigns | List campaigns
[**list_ad_group_assets**](AdCampaignsApi.md#list_ad_group_assets) | **GET** /v1/ads/ad-sets/{adSetId}/assets | List ad-group assets
[**list_ad_keywords**](AdCampaignsApi.md#list_ad_keywords) | **GET** /v1/ads/keywords | List Search keywords
[**list_ad_sets**](AdCampaignsApi.md#list_ad_sets) | **GET** /v1/ads/ad-sets | List ad sets
[**list_ads**](AdCampaignsApi.md#list_ads) | **GET** /v1/ads | List ads
[**list_ads_alerts**](AdCampaignsApi.md#list_ads_alerts) | **GET** /v1/ads/alerts | List ads that need attention
[**list_ads_by_performance**](AdCampaignsApi.md#list_ads_by_performance) | **GET** /v1/ads/performance | Rank ads by performance
[**list_bid_strategies**](AdCampaignsApi.md#list_bid_strategies) | **GET** /v1/ads/bid-strategies | List portfolio bid strategies
[**list_campaign_assets**](AdCampaignsApi.md#list_campaign_assets) | **GET** /v1/ads/campaigns/{campaignId}/assets | List campaign assets
[**list_campaign_negative_keyword_lists**](AdCampaignsApi.md#list_campaign_negative_keyword_lists) | **GET** /v1/ads/campaigns/{campaignId}/negative-keyword-lists | List campaign negative lists
[**list_campaign_negative_keywords**](AdCampaignsApi.md#list_campaign_negative_keywords) | **GET** /v1/ads/campaigns/{campaignId}/negative-keywords | List campaign-level negative keywords
[**list_google_asset_groups**](AdCampaignsApi.md#list_google_asset_groups) | **GET** /v1/ads/campaigns/{campaignId}/asset-groups | List Performance Max asset groups
[**list_google_recommendations**](AdCampaignsApi.md#list_google_recommendations) | **GET** /v1/ads/recommendations | List Google Ads recommendations
[**list_shared_budgets**](AdCampaignsApi.md#list_shared_budgets) | **GET** /v1/ads/shared-budgets | List shared budgets
[**list_tik_tok_smart_plus_reviews**](AdCampaignsApi.md#list_tik_tok_smart_plus_reviews) | **GET** /v1/ads/tiktok-smart-plus-reviews | Review status of every TikTok Smart+ ad of an advertiser
[**remove_ad_group_assets**](AdCampaignsApi.md#remove_ad_group_assets) | **DELETE** /v1/ads/ad-sets/{adSetId}/assets | Remove ad-group assets
[**remove_ad_keyword**](AdCampaignsApi.md#remove_ad_keyword) | **DELETE** /v1/ads/keywords/{keywordId} | Remove a Search keyword
[**remove_campaign_assets**](AdCampaignsApi.md#remove_campaign_assets) | **DELETE** /v1/ads/campaigns/{campaignId}/assets | Remove campaign assets
[**remove_google_asset_group**](AdCampaignsApi.md#remove_google_asset_group) | **DELETE** /v1/ads/campaigns/{campaignId}/asset-groups/{assetGroupId} | Remove a Performance Max asset group
[**replace_campaign_negative_keyword_lists**](AdCampaignsApi.md#replace_campaign_negative_keyword_lists) | **PUT** /v1/ads/campaigns/{campaignId}/negative-keyword-lists | Replace campaign negative lists
[**replace_campaign_negative_keywords**](AdCampaignsApi.md#replace_campaign_negative_keywords) | **PUT** /v1/ads/campaigns/{campaignId}/negative-keywords | Replace campaign-level negative keywords
[**replace_google_listing_group_filters**](AdCampaignsApi.md#replace_google_listing_group_filters) | **PUT** /v1/ads/campaigns/{campaignId}/asset-groups/{assetGroupId}/listing-group-filters | Replace an asset group's listing-group tree
[**update_ad**](AdCampaignsApi.md#update_ad) | **PUT** /v1/ads/{adId} | Update ad
[**update_ad_campaign**](AdCampaignsApi.md#update_ad_campaign) | **PUT** /v1/ads/campaigns/{campaignId} | Update a campaign
[**update_ad_campaign_status**](AdCampaignsApi.md#update_ad_campaign_status) | **PUT** /v1/ads/campaigns/{campaignId}/status | Pause or resume a campaign
[**update_ad_group_assets**](AdCampaignsApi.md#update_ad_group_assets) | **PUT** /v1/ads/ad-sets/{adSetId}/assets | Update ad-group assets
[**update_ad_keyword**](AdCampaignsApi.md#update_ad_keyword) | **PATCH** /v1/ads/keywords/{keywordId} | Update a Search keyword
[**update_ad_set**](AdCampaignsApi.md#update_ad_set) | **PUT** /v1/ads/ad-sets/{adSetId} | Update an ad set
[**update_ad_set_status**](AdCampaignsApi.md#update_ad_set_status) | **PUT** /v1/ads/ad-sets/{adSetId}/status | Pause or resume a single ad set
[**update_ad_status**](AdCampaignsApi.md#update_ad_status) | **PUT** /v1/ads/{adId}/status | Pause or resume a single ad
[**update_bid_strategy**](AdCampaignsApi.md#update_bid_strategy) | **PATCH** /v1/ads/bid-strategies/{strategyId} | Update portfolio bid strategy
[**update_campaign_ad_schedule**](AdCampaignsApi.md#update_campaign_ad_schedule) | **PUT** /v1/ads/campaigns/{campaignId}/ad-schedule | Replace a campaign's ad schedule (dayparting)
[**update_campaign_assets**](AdCampaignsApi.md#update_campaign_assets) | **PUT** /v1/ads/campaigns/{campaignId}/assets | Update campaign assets
[**update_campaign_conversion_goals**](AdCampaignsApi.md#update_campaign_conversion_goals) | **PATCH** /v1/ads/campaigns/{campaignId}/conversion-goals | Update campaign conversion goals
[**update_campaign_targeting**](AdCampaignsApi.md#update_campaign_targeting) | **PUT** /v1/ads/campaigns/{campaignId}/targeting | Edit a Google campaign's device, location, excluded location, language, user list, or audience mode targeting
[**update_google_asset_group**](AdCampaignsApi.md#update_google_asset_group) | **PATCH** /v1/ads/campaigns/{campaignId}/asset-groups/{assetGroupId} | Update a Performance Max asset group



## add_ad_keywords

> models::AddAdKeywords201Response add_ad_keywords(add_ad_keywords_request, idempotency_key)
Add Search ad-group keywords

Adds keywords, or negative keywords, to a Google Search, Amazon Ads or Apple Ads ad group without replacing the ones already there.  Adds one or more keyword criteria to an existing Google Search ad group, without touching the keywords already there (unlike the whole-set diff on `PUT /v1/ads/{adId}`, `keywords`/`negativeKeywords` in `platformSpecificData`, which replaces the set). Set `negative: true` to add ad-group-level negatives instead of positive keywords.  ### Amazon  On an Amazon Ads connection the keywords go to a Sponsored Products or Sponsored Brands ad group (a Sponsored Display ad group returns 422). Positives bid the ad group default. Negatives match exact or phrase: a negative sent without `matchType` is exact, and a broad negative returns 422.  ### Apple Ads  On an Apple Ads connection the keywords go to the ad group in `adSetId` and bid its max CPT. Keywords and negatives match `exact` or `broad`: Apple has no phrase match. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**add_ad_keywords_request** | [**AddAdKeywordsRequest**](AddAdKeywordsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::AddAdKeywords201Response**](addAdKeywords_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## apply_google_recommendations

> models::ApplyGoogleRecommendations200Response apply_google_recommendations(apply_google_recommendations_request)
Apply Google Ads recommendations

Applies Google's optimization suggestions to an ad account, using Google's values or your own; the changes cannot be undone.  Apply up to 100 recommendations. This changes the account (budgets, bidding, keywords, assets) and is not reversible or idempotent. Google offers no validate-only mode for it.  Items run in partial-failure mode, so one stale recommendation does not block the rest.  ### `parameters`  Optional. It takes exactly one key named for the recommendation type, in Google's ApplyRecommendationOperation shape. For example:  - `campaignBudget: { newBudgetAmountMicros }` - `keyword: { matchType, cpcBidMicros }`  Omit it to apply Google's suggested values. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**apply_google_recommendations_request** | [**ApplyGoogleRecommendationsRequest**](ApplyGoogleRecommendationsRequest.md) |  | [required] |

### Return type

[**models::ApplyGoogleRecommendations200Response**](applyGoogleRecommendations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## attach_ad_group_assets

> models::AttachAdGroupAssets201Response attach_ad_group_assets(ad_set_id, attach_ad_group_assets_request)
Attach ad-group assets

Creates sitelinks, callouts, structured snippets, call assets (phone numbers) or image assets and attaches them to a Google ad group in one step.  Creates and attaches sitelinks, callouts, structured snippets, call assets and image assets in one Google mutation. Google shows images only on accounts it deems eligible (account age, policy history, vertical). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Numeric Google platform id. | [required] |
**attach_ad_group_assets_request** | [**AttachAdGroupAssetsRequest**](AttachAdGroupAssetsRequest.md) |  | [required] |

### Return type

[**models::AttachAdGroupAssets201Response**](attachAdGroupAssets_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## attach_campaign_assets

> models::AttachCampaignAssets201Response attach_campaign_assets(campaign_id, attach_campaign_assets_request)
Attach campaign assets

Adds sitelinks, callouts, structured snippets, call assets (phone numbers), images, and a Search campaign's business name and logo to a Google campaign in one step.  Creates and attaches sitelinks, callouts, structured snippets, call assets and image assets in one Google mutation. Google shows images only on accounts it deems eligible (account age, policy history, vertical).  `businessName` and `businessLogo` are attached after that as the campaign's `BUSINESS_NAME` and `BUSINESS_LOGO` assets, with the same checks as `POST /v1/ads/create`. Google may refuse them (advertiser verification, policy):  - When anything else in the request was attached, a refused one is listed in `warnings` (`business_name_not_attached:`, `business_logo_not_attached:`). - When nothing was attached, the request answers `422 invalid_field_value`. - Read their approval status with GET and remove them with DELETE on this path. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Numeric Google platform id. | [required] |
**attach_campaign_assets_request** | [**AttachCampaignAssetsRequest**](AttachCampaignAssetsRequest.md) |  | [required] |

### Return type

[**models::AttachCampaignAssets201Response**](attachCampaignAssets_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## boost_post

> models::BoostPost200Response boost_post(boost_post_request, idempotency_key)
Boost post as ad

Turns an already published post into a paid ad that keeps the post's likes and comments, creating the campaign around it.  By default it provisions the whole hierarchy (campaign, ad set, ad).  A top-level field this endpoint does not accept does not fail the request: the response lists it in `ignoredFields`, with a `warnings` entry, and nothing is applied from it.  ### Attach shape (Meta)  Send `adSetId` to put the ad under an EXISTING ad set instead, so that ad set keeps its learning phase.  That ad set then owns `budget`, `schedule` and `targeting`. Sending any of those alongside `adSetId` is a 400 rather than a silent drop. `budget` is required only without `adSetId`.  `instagramAccountId`, `destinationType`, `whatsappPhoneNumber` and `adSetId` are Meta-only and return 400 on other platforms.  ### Meta accounts  `accountId` may be a Facebook, Instagram or Meta ads (business login) connection.  A business-login connection has no posting account, so pass the post as `platformPostId` (Facebook `pageId_postId` or an Instagram media id). A Zernio `postId` is a 400 there.  ### X  `accountId` may be the posting X account or its X Ads connection: either resolves the other on the same profile.  A Zernio `postId` on an X Ads connection resolves through its X account, and is a 400 when the profile has none (pass `platformPostId` instead).  ### Reddit  `accountId` is the Reddit Ads connection (platform `redditads`). Pass the Reddit post as either:  - `platformPostId` (`t3_abc123` or the bare id) - a Zernio `postId`, which resolves through the Reddit account connected on the same profile (400 when there is none)  Reddit promotes only posts made by a profile of the ad account: a post by any other author returns 422.  Goals:  - traffic - awareness - conversions - video_views (the post must be a video, 422 otherwise) - lead_generation  conversions and lead_generation need a pixel that already received the event (see `promotedObject`).  `leadGenFormId` returns 400: Reddit retired its native lead forms, so `lead_generation` sends people to `linkUrl` and optimizes toward the pixel's Lead event.  Each boost creates a campaign, an ad group carrying the budget, the targeting and the bid, and the ad. `bidStrategy` sets the ad group's bid:  - LOWEST_COST_WITHOUT_CAP (or omitted): automatic bidding (BIDLESS) - LOWEST_COST_WITH_BID_CAP: MANUAL_BIDDING with `bidAmount` as the bid - COST_CAP: MAXIMIZE_VOLUME with `bidAmount` as the cap - Any other strategy returns 422 before anything is created.  ### Messaging boosts (Meta)  Use `goal: engagement` with one of these CTAs:  - `callToAction: WHATSAPP_MESSAGE`: implies WHATSAPP - `MESSAGE_PAGE`: implies MESSENGER - `INSTAGRAM_MESSAGE`: implies INSTAGRAM_DIRECT  `destinationType` alone does not select a messaging CTA. Omit `linkUrl` only for messaging CTAs. Plain link CTAs keep their goal and link behavior when combined with an independent `destinationType`.  The campaign uses OUTCOME_ENGAGEMENT and the ad set uses CONVERSATIONS with the promoted Page. Optional `whatsappPhoneNumber` selects a number already paired with that Page.  Conflicting CTA/destination, instant form, goal, or optimizationGoal inputs return 400. Attach requires the target ad set destination to match.  Existing post references preserve social proof. An Instagram reel rejected by Meta is not re-uploaded as a new post for a messaging boost.  ### Retries  Boosts are NOT idempotent and can take minutes when Meta requires re-hosting an Instagram video, so do not retry on client timeout.  Send an Idempotency-Key header to make retries safe: same key and body replays the original 201, and distinct keys always create distinct ads.  Without the header, an identical request is treated as a retry:  - While one is in flight it returns 409. - Within 10 minutes of a completed boost it returns the already-created ad instead of creating another.  To intentionally duplicate an ad, send distinct Idempotency-Keys (or vary the body, e.g. the name). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**boost_post_request** | [**BoostPostRequest**](BoostPostRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::BoostPost200Response**](boostPost_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## bulk_update_ad_campaign_status

> models::BulkUpdateAdCampaignStatus200Response bulk_update_ad_campaign_status(bulk_update_ad_campaign_status_request, idempotency_key)
Pause or resume many campaigns

Pauses or resumes up to 50 campaigns in one call, with a separate result per campaign so one failure does not block the rest.  Campaigns are updated concurrently, at most 3 at a time per ad account within one request, and the response contains a per-campaign result so a single bad row does not fail the whole batch.  A row the platform throttled has `errorCode: rate_limited` and `retryAfterSeconds`: resend only the failed rows after that wait.  Each campaign is read, written and re-read exactly as PUT /v1/ads/campaigns/{campaignId}/status describes: only the campaign's own switch is written, never its ad sets' or ads' (The Trade Desk excepted: pausing switches off its ad groups and resuming answers 422).  `updated` / `skipped` count campaigns. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**bulk_update_ad_campaign_status_request** | [**BulkUpdateAdCampaignStatusRequest**](BulkUpdateAdCampaignStatusRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::BulkUpdateAdCampaignStatus200Response**](bulkUpdateAdCampaignStatus_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ad_campaign

> models::CreateAdCampaign200Response create_ad_campaign(create_ad_campaign_request, idempotency_key)
Create a standalone campaign

Creates an empty campaign, paused, so you can add ad sets and ads to it afterwards.  Creates a campaign WITHOUT its first ad set / ad, on the platform of the given `accountId`. Ad sets join it later via `existingCampaignId` on the create endpoints.  Created `PAUSED` (TikTok `DISABLE`) unless `status: ACTIVE` where the platform supports it.  **Idempotency:** send an `Idempotency-Key` header to make retries safe.  **Staging:** send `stage: true` to store the create as an ad change instead of sending it. The response is `202`, and POST /v1/ads/changes/{changeId}/confirm creates the campaign later. Meta and Google only. The network is not called at staging and checks the campaign at confirm.  ### Field support  - `specialAdCategories`: Meta-only (400 elsewhere). - `bidStrategy`: Meta and Google (400 elsewhere). Google also accepts `portfolioBidStrategyId` instead. - Budget: Google, X and OpenAI require one (422 without one). OpenAI accepts daily or lifetime, Google only `budgetType: daily`.  ### Platform notes  - Meta: a budget here is campaign-level (CBO) by definition. Omit it for ABO (each ad set carries its own budget). - OpenAI: `goal` sets the campaign objective, and `conversions` needs an active standard conversion event on the account. - Reddit: see below. - LinkedIn: creates the campaign GROUP (our campaign level) and rejects a budget, which lives on the campaign (ad set) level there. It comes back `status: DRAFT`. - The Trade Desk: `goal` is `awareness` (Display) or `video_views` (Video), 422 otherwise. The campaign maximizes reach and takes an optional lifetime budget (paced evenly) and dates. - The Trade Desk creates it with no ad groups, so it always comes back `PAUSED` and spends nothing until an ad group is enabled in The Trade Desk.  ### Reddit  `goal` is one of traffic, awareness, conversions, video_views or lead_generation (422 otherwise). The budget is optional.  - With a budget, the campaign uses Reddit's campaign budget optimization and carries the pixel (see `promotedObject`, which then needs `customEventType` for `conversions`). The budget is daily or lifetime; a lifetime budget needs `endDate` (400 otherwise). - `startDate` / `endDate` set the campaign's schedule and need that campaign budget (400 without one). - Without a budget, each ad set carries its own budget and dates.  ### Amazon Ads  `platformSpecificData` (required) names the ad product and its campaign settings (`AmazonAdsCampaignPlatformData`), and the campaign needs a budget. `goal` must fit the product. `startDate` / `endDate` are calendar days in the profile time zone. Ad groups join it with `existingCampaignId` on POST /v1/ads/create. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_campaign_request** | [**CreateAdCampaignRequest**](CreateAdCampaignRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  Only 2xx responses are stored, so a request that failed with a 4xx can be retried with a corrected body under the SAME key.  |  |

### Return type

[**models::CreateAdCampaign200Response**](createAdCampaign_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ad_set

> models::CreateAdSet201Response create_ad_set(create_ad_set_request, idempotency_key)
Create a standalone ad group

Creates an empty ad group under an existing campaign, ready for ads to be added later.  The ad group is created WITHOUT an ad (Google Ads compliance row C.190). Ads join it later via `adSetId` on POST /v1/ads/create. Supports Google Ads and Reddit Ads; every other platform returns 501.  **Google Ads** (`platform: google`)  - The ad group type follows the campaign: a standard ad group under a Search or Display campaign, a Demand Gen ad group under a Demand Gen campaign. - On a Demand Gen campaign the ad group is always created PAUSED, and `maxCpc` or `status: ACTIVE` returns 400 (Demand Gen bids at the campaign). - `targeting` sets a Demand Gen ad group's locations and languages (`countries`, `regions`, `cities`, `zips`, `metros`, `languages`), created atomically with the ad group. Without it the ad group serves worldwide. - `targeting` returns 400 for any other targeting field, and on campaigns that keep geo on the campaign: Search, Display, and Demand Gen campaigns migrated from Discovery. Edit those with PUT /v1/ads/campaigns/{campaignId}/targeting. - Any other campaign type returns 400 (Performance Max has asset groups instead of ad groups). - A campaign that is not in the ad account, or was removed, returns 404.  **Reddit Ads** (`platform: reddit`)  - `adAccountId` (the Reddit ad account id) is required and must be a selected ad account of the connection (403 otherwise). - When the campaign has no campaign budget, send `budgetAmount` + `budgetType` (a lifetime budget needs `endDate`). - The ad group is optimized for the campaign's objective. `promotedObject.customEventType` is required on a conversions campaign, and the pixel must have received that event, else 422. - It bids with `bidStrategy`/`bidAmount` like POST /v1/ads/create. - Under campaign budget optimization the ad group takes the campaign's bid, goal type, optimization event and pixel, and bid fields return 400. - The ad group must start no earlier than a future campaign start and end no later than the campaign end (400 otherwise). - `targeting` takes the same targeting object as the other ad endpoints (no geo defaults to the US). - A campaign of another ad account returns 404, a Reddit Max campaign 422. - `maxCpc` and `customerId` are Google only (400 on Reddit), and the other Reddit fields return 400 on Google.  ### After creation  Created `PAUSED` unless `status: ACTIVE`. The new ad group has no ad yet, so it will not appear in GET /v1/ads/tree (built purely from `ads` rows) until one is added. Use GET /v1/ads/ad-sets to see it in the meantime.  It can be read, edited and deleted through `/v1/ads/ad-sets/{adSetId}` right away (targeting, schedule, name, `status`, `budget` and bid fields). A budget on an ad group that spends its campaign budget returns 422.  **Idempotency:** send an `Idempotency-Key` header to make retries safe.  **Staging:** send `stage: true` to store the create as an ad change instead of sending it. The response is `202`, and POST /v1/ads/changes/{changeId}/confirm creates the ad group later. Google only: Reddit and Snapchat return 400. Google checks the ad group at confirm. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_set_request** | [**CreateAdSetRequest**](CreateAdSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  Only 2xx responses are stored, so a request that failed with a 4xx can be retried with a corrected body under the SAME key.  |  |

### Return type

[**models::CreateAdSet201Response**](createAdSet_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_bid_strategy

> models::CreateBidStrategy201Response create_bid_strategy(create_bid_strategy_request)
Create portfolio bid strategy

Creates a Google Ads bid strategy that several campaigns can share, such as one target CPA or ROAS.  Attach it to a campaign with `portfolioBidStrategyId` on POST /v1/ads/create, PUT /v1/ads/campaigns/{campaignId}, or PUT /v1/ads/ad-sets/{adSetId}. Attaching a strategy aligned to a shared budget fails there with a 400 (Google's `BIDDING_STRATEGY_AND_BUDGET_MUST_BE_ALIGNED`); this is not retryable. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_bid_strategy_request** | [**CreateBidStrategyRequest**](CreateBidStrategyRequest.md) |  | [required] |

### Return type

[**models::CreateBidStrategy201Response**](createBidStrategy_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_google_asset_group

> models::CreateGoogleAssetGroup200Response create_google_asset_group(campaign_id, create_google_asset_group_request)
Create a Performance Max asset group

Adds an asset group with its assets and optional product targeting to a Performance Max campaign, or just validates it without creating anything.  The group, any new assets, their links and an optional listing-group tree are created in one atomic request, so Google checks the asset minimums (for non-retail campaigns) against the whole set. Created PAUSED unless status is ENABLED. validateOnly: true runs Google's validation without creating anything.  A campaign that is not Performance Max returns 400 on campaignId (add an ad group with POST /v1/ads/ad-sets instead). A missing or removed campaign returns 404. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google Ads campaign id. | [required] |
**create_google_asset_group_request** | [**CreateGoogleAssetGroupRequest**](CreateGoogleAssetGroupRequest.md) |  | [required] |

### Return type

[**models::CreateGoogleAssetGroup200Response**](createGoogleAssetGroup_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_shared_budget

> models::CreateSharedBudget201Response create_shared_budget(create_shared_budget_request)
Create a shared budget

Creates a daily Google Ads budget that several campaigns can share.  Creates a daily shared campaign budget (`explicitly_shared: true`, standard delivery) that several campaigns can draw from. A lifetime budget returns 422, like every Google budget. Google refuses some bidding strategies on a shared budget; that error surfaces when a campaign is moved onto it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_shared_budget_request** | [**CreateSharedBudgetRequest**](CreateSharedBudgetRequest.md) |  | [required] |

### Return type

[**models::CreateSharedBudget201Response**](createSharedBudget_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_standalone_ad

> models::CreateStandaloneAd200Response create_standalone_ad(create_standalone_ad_request, idempotency_key)
Create standalone ad

Creates a paid ad with your own creative, building the campaign and ad set it needs or adding it to existing ones.  This is the general create ad endpoint, also for lead ads and lead form ads (instant form ads on Meta, lead gen form ads on LinkedIn): create the lead form with POST /v1/ads/lead-forms, then pass its id as `leadGenFormId` with `goal: lead_generation` so the ad opens that form.  Click-to-Message ads use POST /v1/ads/messaging.  **The ad goes live by default**: leaving `status` out creates every level switched on, except for Google Performance Max and Demand Gen campaigns and The Trade Desk, which are always created paused.  - Send `status: PAUSED` to hold it, or `stage: true` to review the create before it reaches the network. - On Meta each ad account takes 30 creates per 5 minutes. `validateOnly` checks count against that cap; staging does not, and the confirm counts as the create.  Works across Meta, Google Ads, Pinterest, TikTok, X, LinkedIn, OpenAI Ads (ChatGPT Ads), Reddit Ads, Microsoft Ads, Snapchat Ads and Amazon Ads (Sponsored Products, Sponsored Brands and Sponsored Display, see `AmazonAdsPlatformData`). Per-platform required fields, budget minimums, and video-ad rules are documented on each property below.  ### Ad accounts by Zernio  On an ad account opened with `POST /v1/connect/{platform}/zernio-managed`, the ad is created paused and goes through the Zernio check, then Meta review or Google review, before it delivers.  - The response carries `managedReview` (`status: pending`). The decision arrives as `ad.review.approved` or `ad.review.rejected`, and in `GET /v1/ads/managed/reviews`. - Not available on these accounts (`400`): ads about credit, financial products, gambling, social issues or politics, targeting Singapore or Taiwan, and Reach & Frequency (`buyingType: RESERVED`). `GET /v1/ads/managed/capabilities` lists them. - An account paused for a low balance answers `409` until you top up.  ### Request shapes  The body selects one of these mutually exclusive shapes:  - Legacy single-creative shape (all platforms, the default). - Meta-only multi-creative shape via the creatives array: one ad set with N ads sharing budget and targeting. - Attach shape via adSetId: adds one new ad to an existing ad set, inheriting its budget, targeting, and schedule (Meta, Google Ads, TikTok, and LinkedIn).  On LinkedIn, adSetId in the attach shape is the existing Campaign id, and the budget, schedule, targeting and bidding fields must be omitted. `goal` may be omitted too (taken from the Campaign's objective), and the created ad's `targeting` echoes the Campaign's audience.  ### Google Performance Max  Set `campaignType: \"pmax\"` and supply `assetGroup` with text, images by role, business name and finalUrl. This creates a daily budget, PAUSED campaign and asset group atomically.  - `validateOnly: true` validates the complete request with Google without creating or persisting resources. - Read assets with `GET /v1/ads/campaigns/{campaignId}/asset-groups`. - The logo is required; video is optional via `assetGroup.youtubeVideoId`. - Brand guidelines are disabled at creation. - All supplied asset links are validated together against Google's minimum asset requirements. - PMax rejects ACTIVE creation, portfolio bidding, bid caps, legacy creative fields and attach shapes. - Geo and language targeting are supported; omitted geo targets all locations. - PMax does not require top-level goal, headline, body or linkUrl. - `merchantCenter` links the campaign to a Merchant Center feed and adds one all-products listing group to the asset group. Google rejects the whole create (nothing is created) when the ad account is not linked to that Merchant Center.  Supported bidding:  - Omitted or LOWEST_COST_WITHOUT_CAP: Maximize Conversions. - COST_CAP plus bidAmount: target CPA. - LOWEST_COST_WITH_MIN_ROAS plus roasAverageFloor: Maximize Conversion Value with target ROAS.  ### Google Demand Gen  Set `campaignType: \"demand_gen\"` and supply `demandGen`. One atomic request creates a daily budget, PAUSED campaign, one ad group and one ad. The ad is:  - a multi-asset image ad by default; - a video responsive ad when `demandGen.youtubeVideoIds` is sent; - a carousel ad (2 to 10 cards) when `demandGen.carouselCards` is sent.  Targeting and validation:  - Geo (countries, regions, cities, zips, metros) and languages go on the ad group, as Demand Gen requires. - `demandGen.channels` sets the ad group's channel controls. - `demandGen.audience` builds a Google Audience (user lists, interests, custom audiences, age ranges, genders) attached to the ad group, or `demandGen.audienceId` attaches an existing one. - `validateOnly: true` validates everything with Google without creating resources.  Supported bidding:  - Omitted or LOWEST_COST_WITHOUT_CAP: Maximize Conversions. - COST_CAP plus bidAmount: target CPA. - LOWEST_COST_WITH_MIN_ROAS plus roasAverageFloor: target ROAS. - LOWEST_COST_WITH_BID_CAP plus bidAmount: target CPC. Without bidAmount: Maximize clicks with no target CPC.  The created ad carries the native `platformCampaignId`, `platformAdSetId` (ad group) and `platformAdId`. After creation:  - Activate with PUT /v1/ads/campaigns/{campaignId}/status. - Edit budget, bidding and name with the regular campaign endpoints. - Edit creative, channels, audience and ad group targeting with PUT /v1/ads/{adId} (`demandGen`, `targeting`).  To grow an existing Demand Gen campaign, send one of these (neither takes budget, bidding or schedule fields; both support `validateOnly`):  - `existingCampaignId`: adds a PAUSED ad group, with its own geo, languages, channels and audience, plus its ad. - `adSetId`: adds a PAUSED ad to that ad group.  ### Meta creative options  Meta accepts `creativeFeatures` on the single and attach shapes and as defaults for `creatives[]`; an item replaces the whole feature map.  `promotion` is not supported on any shape, and any object is rejected with 400.  Reusing `existingCreativeId` uses the existing creative settings instead of new settings. Requested settings are persisted for lists, exports, and default ad-detail reads.  ### Meta required fields per shape  A missing field is a 400 naming it in `param`.  - Every shape that builds a new ad set (no `adSetId`, `existingCampaignId` or `buyingType: \"RESERVED\"`): `budgetAmount`. `budgetType` defaults to daily, and a lifetime budget without `endDate` ends 7 days after it starts (see `appliedDefaults`). - Single image or video (the default), also with `adSetId`: `headline` (max 255), `body`, `callToAction`, and exactly one of `imageUrl` / `video`. A catalog template creative takes none, and ignores and does not upload any sent. - Single image or video also needs `linkUrl`, unless the goal is `lead_generation` or `page_visits` or `leadGenFormId` is set. - Goal `engagement` with `optimizationGoal: POST_ENGAGEMENT` and no `linkUrl` builds a post with no link and no button: `body` and one image or video only. `headline` is the video title. - On that post ad, `callToAction`, `callToActionLink`, `description` and `caption` return 400. It does not apply with `adSetId`, `translations` or `leadGenFormId`. - `bodies[]` / `headlines[]` text variations: `body`, one list with 2+ items, `callToAction`, `imageUrl` or `video`, and `linkUrl` unless the goal is `lead_generation` or `leadGenFormId` is set. `headline` is not required. - `placementAssets`: `headline`, `body`, `callToAction`, and `linkUrl` with the same exemptions as the single shape; the media comes from `placementAssets`. - `carouselCards`, also with `adSetId`: `body`, `callToAction`, and `linkUrl` unless the goal is `lead_generation` or `leadGenFormId` is set. `headline` is not required. Each card takes `imageUrl` or `video`. - `creatives[]`: per entry `headline`, `body`, `callToAction`, `imageUrl` or `video`, and `linkUrl` unless the goal is `lead_generation`. Top-level `body` is not required. - `dynamicCreative`: `imageUrls` or `videoUrls`, `callToActionTypes`, and `linkUrls` unless the goal is `lead_generation`. Top-level `body` is not required. - `existingCreativeId`: no creative fields. - Goal `page_likes`: `body` only. - Goal `lead_generation` always needs `leadGenFormId`, except with `existingCreativeId`.  ### Meta activation  Meta builds the campaign, ad set and ads PAUSED and switches the requested levels to ACTIVE as the last step.  When Meta refuses that switch, or the connection drops, after Zernio's retries, the request still answers 201 and nothing is deleted:  - The refused level and every level below it stay PAUSED. - Levels above it that already went ACTIVE stay ACTIVE. - The ad comes back with `status: paused` and its `configuredStatus` as read back from Meta. - A switch Meta applied although its answer was lost counts as ACTIVE, since Zernio reads the status back first.  `message` says not everything is ACTIVE. `warnings` carries one entry starting with `activation_failed:` that quotes Meta's code, subcode and message, and names what was kept PAUSED and what was switched ACTIVE.  That warning also lists the calls that switch the PAUSED ones on later, in this order, with status `active`:  1. PUT /v1/ads/campaigns/{campaignId}/status 2. PUT /v1/ads/ad-sets/{adSetId}/status 3. PUT /v1/ads/{adId}/status  On the `creatives[]` shape, only the ads Meta refused stay PAUSED when the campaign and ad set went through. A Reach and Frequency ad is created ACTIVE and is never listed as kept PAUSED. With an `Idempotency-Key`, a retry replays this 201.  ### LinkedIn  LinkedIn creates an ad backed by a Direct Sponsored Content \"dark post\" authored by a Company Page (see `organizationId`). An `imageUrl` with `linkUrl` publishes an article link ad by default; set `platformSpecificData.imageLinkFormat: \"single_image\"` for a Single Image Ad. A `video` publishes a Single Video Ad.  - Supported goals: engagement, traffic, awareness, video_views, lead_generation, job_applicants and conversions. - `conversions` creates a `WEBSITE_CONVERSION` campaign; `platformSpecificData.conversionRuleIds` links your conversion rules to it. - Video ads use the `video` field; video_views requires a video. - Traffic ads require `linkUrl`.  ### Reddit Ads  Use the `accountId` of a `redditads` connection and an `adAccountId` like `a2_abc123`. Zernio creates a campaign, an ad group carrying the budget, schedule, targeting and pixel, and an ad running a new promoted post. The post is authored by the ad account's first profile (422 when it has none).  The creative format follows the body:  - `carouselCards`: a carousel. - `video`: a video ad. - `imageUrl`: an image ad. - None of them: a text ad, which cannot link out (`linkUrl` is a 400 there; `body` is required).  `creatives[]` and `validateOnly` are refused. `adSetId` adds the ad, in any of these formats, to an existing ad group, and `existingCampaignId` creates a new ad group in an existing campaign.  Reddit throttling surfaces as 429 `rate_limited` with `platform: reddit`; retry after a delay. To promote an existing Reddit post, use POST /v1/ads/boost.  ### Microsoft Ads  Use the `accountId` of a `microsoftads` connection and its numeric `adAccountId`. Zernio creates a Search campaign carrying the daily budget, the locations, the languages and the `campaignNegativeKeywords`, an ad group carrying the schedule and the `negativeKeywords`, a responsive search ad and the `keywords`.  - `goal` is `traffic`; `budgetType` must be `daily`. - `headline`, `body` and `linkUrl` are required. `additionalHeadlines` and `additionalDescriptions` complete the ad to 3 to 15 headlines (30 characters) and 2 to 4 descriptions (90 characters). Send all of them to control every line searchers read. - Missing ones are filled from the brand in the link's domain (`www.acme-studio.co.uk` gives `Shop Acme Studio`, `Visit Acme Studio`; descriptions `Learn more about Acme Studio.`, `Visit Acme Studio today.`), never from `name`. A link with no brand to read (an IP address) returns 400 naming `additionalHeadlines`. - At least one location is required: `countries` (ISO codes), `regions`, `cities` or `metros`. - `regions`, `cities` and `metros` take Google geo target ids, as on Google creates (look them up with GET /v1/ads/targeting/search on a Google account). Zernio maps each to its Microsoft location; one Microsoft cannot target returns 422 naming it. - City radius, postal codes and other targeting fields are not available. - `languages` (ISO codes) sets the campaign languages. Without it the campaign targets every language. - Accepted language codes: sq, bg, hr, cs, da, nl, en, et, fi, fr, de, el, hu, it, ja, lv, lt, mt, no, nb, pl, pt, ro, sk, sl, es, sv, zh-TW and zh-Hant. - `excludedLocations` returns 422. - Negative keywords match `exact` or `phrase` (a bare string is `phrase`); `broad` returns 422. - Bid fields, sitelinks, callouts, structured snippets, call assets, `businessName`, `longHeadline` and a `campaignType` other than `search` return 422; `images.logo` is ignored.  Without `status`, every level is switched on and the campaign spends once Microsoft approves the ad: send `status: PAUSED` to create it paused. A failed step deletes the campaign the call created.  `existingCampaignId` adds a new ad group, with its ad, `keywords` and `negativeKeywords`, to an existing Microsoft Search campaign in the ad account (404 when it is not there).  - The campaign keeps its own budget, locations, languages and campaign negatives: those fields return 422. - `startDate` and `endDate` set the new ad group's dates. - `status: PAUSED` pauses only the new ad group, and a failed step deletes only that ad group. - `adSetId` is not available.  ### Snapchat Ads  Use the `accountId` of a `snapchatads` connection signed in through GET /v1/connect/snapchatads/ads and an ad account UUID as `adAccountId`. A connection that only holds a pasted Snap Pixel token returns 422 `ads_connection_required`. Zernio creates a campaign, an ad squad carrying the budget, schedule, bid and targeting, and a Snap Ad.  - `goal`: `awareness`, `engagement`, `video_views`, `traffic` or `conversions` (needs a Snap Pixel, `promotedObject.pixelId` or the ad account's first). - `headline` (34 characters) is required; `businessName` is the brand name (32 characters). `body` is ignored: a Snap Ad has no body text. - One image (`imageUrl`, JPEG or PNG up to 5 MB) or video (`video.url`, up to 1 GB); no `creatives[]`. `linkUrl` must be https. - The budget sits on the ad squad: daily at least 5 in the account currency, lifetime needs `endDate`. - `bidStrategy` `LOWEST_COST_WITH_BID_CAP` or `COST_CAP` takes `bidAmount` (at least 0.01). - `existingCampaignId` adds a new ad squad and ad to a campaign; `adSetId` adds the ad to an existing ad squad. `validateOnly` returns 501.  Without `status`, every level is switched on: send `status: PAUSED` to create it paused. A failed step deletes what the call created.  ### Staging  Send `stage: true` to store the create as an ad change instead of sending it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm creates the ad later. Meta and Google only.  Google validates a staged Performance Max or Demand Gen create. Meta is not called at staging, and neither is Google for a search or display ad: the network checks those at confirm.  Media is fetched at confirm. An upload in Zernio's temporary storage is copied to permanent storage at staging, and the staged change points at the copy. A presigned URL returns 400 with `stage`.  ### Default changes  Defaults this endpoint changed, with the version they took effect in, so a request can pin the previous behaviour by sending the field.  | Version (date) | Field | Before | After | |---|---|---|---| | 1.516.0 (2026-11-06) | `campaignType` with `existingCampaignId` (Google) | `display` | The existing campaign's own type (Search, Display or Demand Gen; any other type returns 422) |  The 1.516.0 changelog also listed `budgetLevel` and `retryOnServerError` for this endpoint; their defaults did not change in that version.  ### Idempotency  This endpoint is not idempotent at the platform level: a blind retry creates a second campaign/ad set/ad. Send an `Idempotency-Key` header to make retries safe.  - The first request with a given key creates the ad and we store the response. - A retry with the same key replays that exact response (with `Idempotent-Replayed: true`) instead of creating duplicates. - Reusing a key with a different body returns 422. - A key whose first request is still in flight returns 409 (retry after a short backoff). - If the first request is cut off mid-create (for example by a function timeout), its key can stay in progress and keep returning 409 until it expires. Use a new key to retry sooner, after checking whether the ad was created. - Keys are scoped to your credential and expire after 24h. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_standalone_ad_request** | [**CreateStandaloneAdRequest**](CreateStandaloneAdRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::CreateStandaloneAd200Response**](createStandaloneAd_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ad

> models::DeleteAccountGroup200Response delete_ad(ad_id, stage)
Cancel an ad

Deletes an ad on the platform while keeping its history, and removes empty parents only when they were created through this API.  The ad is deleted on the platform and marked as cancelled in the database. It is preserved for history.  - OpenAI Ads has no delete API: the ad is archived instead (a terminal state, the closest equivalent). - Reddit Ads has no delete either: the ad is archived (`configured_status` ARCHIVED).  - Amazon Ads archives the ad (state ARCHIVED). Archiving is permanent. - The Trade Desk has no ad entity: the ad is the creative an ad group serves, so deleting it takes that creative off the ad group. The creative itself is kept.  To delete a whole campaign on purpose use `DELETE /v1/ads/campaigns/{campaignId}`.  ### Parents  Only the ad is deleted; a campaign or ad set is never deleted while it still holds another ad. Parents created outside Zernio, and the parents of an ad imported from the platform, are always kept.  ### Meta  When the ad set and campaign were created by Zernio (by `POST /v1/ads/create` or `POST /v1/ads/boost`) and Meta lists no other ad in the ad set (archived ads count), the emptied ad set is deleted too. The campaign follows once it holds no other ad set.  ### LinkedIn  The ad is a creative inside a campaign inside a campaign group.  - The creative is always removed. - The campaign is removed only when Zernio created it and LinkedIn lists no other creative in it that is not archived, canceled or deleted. - The campaign group is removed only when Zernio created it and LinkedIn lists no other campaign in it that is not canceled or deleted (archived campaigns count).  If the creative itself cannot be removed the request fails and no parent is touched.  ### X  The ad is a promoted post inside a line item inside a campaign.  - The promoted post is always removed. - The line item is removed only when Zernio created it (by `POST /v1/ads/create` or `POST /v1/ads/boost`) and X lists no other undeleted promoted post in it. - The campaign is removed only when Zernio created it and X lists no other undeleted line item in it.  If X refuses the promoted post delete the request fails and no parent is touched. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** |  | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |

### Return type

[**models::DeleteAccountGroup200Response**](deleteAccountGroup_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ad_campaign

> models::DeleteAdCampaign200Response delete_ad_campaign(campaign_id, delete_ad_campaign_request)
Delete a campaign

Deletes a campaign on its platform, including a campaign that never got any ads.  Only the campaign itself is sent to the platform:  - Meta, Google, TikTok, LinkedIn and X delete it. - OpenAI, Reddit and Pinterest have no campaign delete and archive it instead (see below).  - Amazon archives the campaign: archiving is Amazon's delete, it is permanent, and the campaign stays in reports. - The Trade Desk archives the campaign, which cannot be undone.  Locally, all Ad documents for this campaign are marked `status: cancelled`.  ### Empty campaigns  A campaign with zero ads has no local Ad documents to resolve, so it is invisible to `/v1/ads/tree` and this endpoint would 404. That state comes from the two-step create flow (campaign, then ads via `existingCampaignId`) whenever Meta rejects the ad step.  To delete such a shell, send `accountId` in the body or the query string. We skip the local lookup entirely and forward the delete to the platform of that connection. `accountId` is ignored when the campaign does have ads.  ### Google, TikTok, LinkedIn, Pinterest, Reddit and OpenAI  Google, TikTok, LinkedIn, Pinterest and Reddit take the ad account from the synced campaign (OpenAI needs none). When the campaign was never synced (or is synced under several ad accounts), the answer is 409 `invalid_resource_state` on `campaignId` and nothing is deleted: sync the ad account and retry.  Before deleting on Google, TikTok, LinkedIn, Pinterest, OpenAI or Reddit, Zernio asks the platform whether the campaign still holds ad groups or ads. Google asset groups count; on LinkedIn, campaigns inside the campaign group count.  If it does, or the platform cannot confirm it has none (a TikTok Smart+ campaign), the answer is 409 `invalid_resource_state` on `campaignId` and nothing is deleted. Either:  - sync the ad account and delete the campaign again so its ads are cancelled with it, or - delete them on the platform first.  ### X  On X the ad account comes from the synced campaign, which wins over `adAccountId`. When the campaign was never synced, send `adAccountId` too.  Before deleting, Zernio asks X whether the campaign still holds undeleted line items (ads not synced yet). If it does, the answer is 409 `invalid_field_value` on `campaignId` and nothing is deleted.  - Line items that hold promoted posts: sync the ad account and retry. - Line items without promoted posts never sync, so delete them in X Ads Manager first.  ### Reddit Ads  Reddit Ads has no delete: the campaign is archived instead (`configured_status` ARCHIVED), which stops delivery for good. Its ad groups and ads keep their own switches but cannot deliver under an archived campaign.  ### OpenAI Ads  OpenAI Ads has no delete either: the campaign is archived (state `archive`). Its ad groups and ads are not touched on OpenAI. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Platform campaign ID | [required] |
**delete_ad_campaign_request** | [**DeleteAdCampaignRequest**](DeleteAdCampaignRequest.md) |  | [required] |

### Return type

[**models::DeleteAdCampaign200Response**](deleteAdCampaign_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ad_set

> models::DeleteAdSet200Response delete_ad_set(ad_set_id, stage)
Delete an ad set

Deletes an ad set and its ads while keeping the campaign, archiving it instead on platforms without a hard delete.  Locally, every Ad document under the ad set is marked `status: cancelled`.  Delete is soft on platforms that have no hard delete: LinkedIn moves the campaign to `PENDING_DELETION`, Pinterest, Reddit, Amazon and The Trade Desk archive the ad group (permanent on Amazon and The Trade Desk), and X soft-flags the line item. Google removes the ad group. All remain readable for reporting. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Platform ad set ID | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |

### Return type

[**models::DeleteAdSet200Response**](deleteAdSet_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## dismiss_ads_alert

> models::DismissAdsAlert200Response dismiss_ads_alert(alert_id)
Dismiss an ads alert

Hides an alert from `GET /v1/ads/alerts` for 30 days for the calling user. If the problem is still there after that, the alert comes back. It also comes back earlier when a warning to check billing or the ad account turns into a confirmed problem. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**alert_id** | **String** | The `id` of an alert from GET /v1/ads/alerts. | [required] |

### Return type

[**models::DismissAdsAlert200Response**](dismissAdsAlert_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## dismiss_google_recommendations

> models::ApplyGoogleRecommendations200Response dismiss_google_recommendations(dismiss_google_recommendations_request)
Dismiss Google Ads recommendations

Dismisses Google optimization suggestions so Google stops showing them.  Dismiss up to 100 recommendations so Google stops suggesting them. Items run in partial-failure mode. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**dismiss_google_recommendations_request** | [**DismissGoogleRecommendationsRequest**](DismissGoogleRecommendationsRequest.md) |  | [required] |

### Return type

[**models::ApplyGoogleRecommendations200Response**](applyGoogleRecommendations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## duplicate_ad

> models::DuplicateAd200Response duplicate_ad(ad_id, idempotency_key, duplicate_ad_request)
Duplicate an ad

Copies a single Meta ad, optionally into another ad set, created paused so you can review it before launch.  It duplicates the ad via Meta's native `POST /{ad-id}/copies`. The copy is created paused.  - `adSetId` retargets the copy into another ad set; omitted = the source's own ad set. - Accepts the Zernio ad id or the platform ad id. - A sync discovery starts automatically and runs after the response (`syncAfter: false` to skip). The copy is readable through Zernio once it finishes, usually within a few minutes. Until then, calls that take a copied id return 404, so retry them.  ### Creative settings  Creative settings returned by Meta, including explicit promotion metadata and creativeFeatures, are preserved when the native copy requires a creative rebuild. Metadata Meta does not return cannot be recovered.  ### Fallback rebuild  When Meta refuses the native copy with its capability error (code 3), which happens for some creatives built by other tools, the ad is rebuilt instead:  1. A new creative from the source's returned spec. 2. A new ad in the target ad set, carrying the source name, status option, rename options and tracking specs. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Zernio ad ID or platform ad ID | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  Only 2xx responses are stored, so a request that failed with a 4xx can be retried with a corrected body under the SAME key.  |  |
**duplicate_ad_request** | Option<[**DuplicateAdRequest**](DuplicateAdRequest.md)> |  |  |

### Return type

[**models::DuplicateAd200Response**](duplicateAd_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## duplicate_ad_campaign

> models::DuplicateAdCampaign200Response duplicate_ad_campaign(campaign_id, duplicate_ad_campaign_request, idempotency_key)
Duplicate a campaign

Copies a campaign with its ad sets, ads, creatives and targeting, created paused so you can review it before launch.  Ad sets, ads, creatives, and targeting are copied by default (`deepCopy: true`). The copy is created paused so callers can review before launching.  ### Per-platform implementation  - **Meta** copies one level at a time with Meta's `/copies` endpoint. See below. - **TikTok** has no native copy primitive. See below. - **LinkedIn** has no native copy primitive. See below. - **Google** copies Performance Max campaigns in one atomic request. See below. - Other platforms return 501 Not Implemented.  ### Meta  Zernio copies the campaign, then each of its ad sets (DELETED and ARCHIVED ones are skipped), then each ad of every ad set. So a campaign of any size copies: Meta refuses a single deep copy of 3 or more objects.  - `statusOption` applies at every level. - If any child copy fails, the partial copy is deleted and the request fails with Meta's error, so a retry starts clean. - Each copied object takes a few seconds, so a large campaign takes minutes to answer.  ### TikTok  Zernio walks the source graph (`/v2/campaign/get/`, `/v2/adgroup/get/`, `/v2/ad/get/`) and recreates each entity via the corresponding `/create/` endpoints. It carries over budget / targeting / bid_type / bid_price / deep_bid_type / creative fields. Spark Ad linkage (`tiktok_item_id`) is preserved.  ### LinkedIn  Zernio walks the source CampaignGroup → Campaigns → Creatives and recreates each entity. It carries over these fields, plus every Creative's `content` object verbatim:  - `type` / `costType` / `unitCost` / `optimizationTargetType` - `creativeSelection` / `objectiveType` / `format` - `dailyBudget` / `totalBudget` / `targetingCriteria` / `runSchedule`  `statusOption: INHERITED_FROM_SOURCE` is evaluated **per entity**: any Group / Campaign / Creative whose source is `ACTIVE` gets its clone activated too.  Duplicating an ACTIVE campaign with `INHERITED_FROM_SOURCE` starts a second front of spend the moment the clone activates. The safe default is `PAUSED`.  ### Google  Performance Max campaigns only; any other Google campaign type returns 501 naming its channel. Zernio reads the campaign and recreates it in one atomic Google request, so a copy either exists whole or not at all.  - The copy is always created paused. `statusOption` other than `PAUSED` and `deepCopy: false` return 400. - The name is `renamePrefix` + the source name + `renameSuffix`. With neither sent, the suffix defaults to ` (Copy)`. `NO_RENAME` returns 400 because Google campaign names are unique per account. Asset groups are renamed only under `DEEP_RENAME`. - `startTime` and `endTime` are whole days in the customer's timezone. Without `startTime` the copy starts when created. Without `endTime` the source's end date is kept. - Copied budget: a shared budget is reused, so the copy shares its spend; a daily budget is recreated. - Copied bidding: a portfolio strategy, Maximize conversions with its target CPA, or Maximize conversion value with its target ROAS. - Copied campaign settings: Merchant Center feed and vehicle listings, location, language, proximity and ad schedule criteria, negative keywords, negative keyword lists, sitelinks and other campaign assets, tracking template and URL parameters, geo target type and automated asset settings. - Copied asset groups: every asset group with its assets, listing tree, search themes and audience signals. - Assets Google created automatically are not copied; Google regenerates them. - Anything else returns 422 naming each setting that cannot be copied, and nothing is created: other bidding strategies or budget types, other campaign criteria or shared set types, brand guidelines, conversion goals set on the campaign, audiences scoped to an asset group, and listing trees that are not Shopping trees. - `adSetIdMap` and `adIdMap` both map each source asset group id to its copy.  ### Sync  The copy exists on the platform when this call returns. The new hierarchy reaches our DB through a sync discovery that starts automatically and runs after the response, usually within a few minutes.  Poll `/v1/ads/tree` until it appears; until then, calls that take a copied id return 404, so retry them. Set `syncAfter: false` to skip the sync; the copy then appears on a later scheduled sync. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Source platform campaign ID | [required] |
**duplicate_ad_campaign_request** | [**DuplicateAdCampaignRequest**](DuplicateAdCampaignRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  Only 2xx responses are stored, so a request that failed with a 4xx can be retried with a corrected body under the SAME key.  |  |

### Return type

[**models::DuplicateAdCampaign200Response**](duplicateAdCampaign_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## duplicate_ad_set

> models::DuplicateAdSet200Response duplicate_ad_set(ad_set_id, duplicate_ad_set_request, idempotency_key)
Duplicate an ad set

Copies an ad set, optionally with its ads and into another campaign, created paused so you can review it before launch.  The copy is created paused so callers can review before launching. `campaignId` retargets the copy into another campaign; omitted = the source's own campaign.  **Meta:** ads and creatives are included by default (`deepCopy: true`).  - The ad set is copied with Meta's `/copies` endpoint, then each of its ads (DELETED and ARCHIVED ones are skipped) into the new ad set. - So an ad set with any number of ads copies: Meta refuses a single deep copy of 3 or more objects. - `statusOption` applies to the ad set and every ad. - If an ad copy fails, the partial ad set copy is deleted and the request fails with Meta's error. - The copy keeps the source's placements. Meta refuses a source whose `instagram_positions` include `explore_home` without `explore`, and its copy takes no placements. That is a 400 with nothing copied: edit the source's `targeting.placements` with PUT /v1/ads/ad-sets/{adSetId} first. - A sync discovery starts automatically and runs after the response (`syncAfter: false` to skip). The copy is readable through Zernio once it finishes, usually within a few minutes. Until then, calls that take a copied id return 404, so retry them. - `websiteOnly: true` rebuilds each ad (new creative on `/adcreatives`, new ad) instead of copying it, so the creative carries `applink_treatment: web_only`.  TikTok: the ad group is read and recreated under the campaign with its targeting, bidding, budget and schedule (start reset to now); `deepCopy: true` recreates its ads too (default false). `startTime`, `endTime` and `renameStrategy` are ignored and `statusOption` must be PAUSED or absent. The copy appears on the next discovery sync. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Source platform ad set ID | [required] |
**duplicate_ad_set_request** | [**DuplicateAdSetRequest**](DuplicateAdSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  Only 2xx responses are stored, so a request that failed with a 4xx can be retried with a corrected body under the SAME key.  |  |

### Return type

[**models::DuplicateAdSet200Response**](duplicateAdSet_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edit_campaign_negative_keyword_lists

> models::ReplaceAdNegativeKeywordListKeywords200Response edit_campaign_negative_keyword_lists(campaign_id, edit_campaign_negative_keyword_lists_request, idempotency_key)
Attach or detach campaign negative lists

Attaches and detaches single shared negative keyword lists on a Google campaign without resending the full set. The lists and their keywords are not changed.  - `remove` wins over `add` for the same list. - A list already attached is not attached twice; a list not attached is skipped on remove. - Every list in `add` must belong to the campaign customer and have type NEGATIVE_KEYWORDS. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** |  | [required] |
**edit_campaign_negative_keyword_lists_request** | [**EditCampaignNegativeKeywordListsRequest**](EditCampaignNegativeKeywordListsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::ReplaceAdNegativeKeywordListKeywords200Response**](replaceAdNegativeKeywordListKeywords_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edit_campaign_negative_keywords

> models::EditCampaignNegativeKeywords200Response edit_campaign_negative_keywords(campaign_id, edit_campaign_negative_keywords_request, idempotency_key)
Add or remove campaign-level negative keywords

Adds and removes single campaign-level negative keywords on a Google campaign without resending the full set.  - `remove` matches by text (any case) and match type, and wins over `add` for the same keyword. - Keywords already on the campaign are not added twice; keywords not on it are skipped on remove. - Changes go to Google in `create`/`remove` mutates of up to 5,000 operations, like the full replace.  The platform is always discovered from the campaign itself; a campaign on another platform than Google or Amazon returns 501 rather than 404, whether or not `platform` was sent.  ### Amazon  On an Amazon Sponsored Products campaign `add` creates the missing negatives and `remove` archives the matching ones (text and match type, case-insensitive). A negative without `matchType` is exact; broad returns 422. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Platform campaign ID | [required] |
**edit_campaign_negative_keywords_request** | [**EditCampaignNegativeKeywordsRequest**](EditCampaignNegativeKeywordsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::EditCampaignNegativeKeywords200Response**](editCampaignNegativeKeywords_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edit_google_asset_group_assets

> models::EditGoogleAssetGroupAssets200Response edit_google_asset_group_assets(campaign_id, asset_group_id, edit_google_asset_group_assets_request)
Link or unlink asset group assets

Links new or existing assets to a Performance Max asset group and unlinks others in one change, keeping unlinked assets in the account library.  Link existing assets or new content to the asset group, and unlink assets, in one atomic request.  - Links are applied before unlinks, so swapping the last asset of a role does not trip Google's per-role minimum. - Unlinking removes the link only; the asset stays in the account library. - validateOnly: true validates without writing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google Ads campaign id. | [required] |
**asset_group_id** | **String** | Google asset group id. | [required] |
**edit_google_asset_group_assets_request** | [**EditGoogleAssetGroupAssetsRequest**](EditGoogleAssetGroupAssetsRequest.md) |  | [required] |

### Return type

[**models::EditGoogleAssetGroupAssets200Response**](editGoogleAssetGroupAssets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad

> models::GetAd200Response get_ad(ad_id, live, account_id)
Get ad details

Shows one ad with its creative, targeting, status and performance metrics.  ### Google Search ads  Google Search ads include current creative.headlines, creative.descriptions, creative.finalUrls and, when set, creative.path1 and creative.path2, preserving pinnedField. Top-level cachedAt and stale report cache freshness. Google mutations invalidate this read.  RSA enrichment requires a stored advertisingChannelType of SEARCH. Ads with an unknown or other channel return their stored details without a Google read. If RSA enrichment fails, the stored ad is returned with HTTP 200 and without cache metadata.  ### Accepted ad ids  The `{adId}` path segment accepts any identifier dialect Zernio indexes for the ad:  - the Zernio internal `_id` (24-char hex) - Meta's numeric `platformAdId` (the value shipped in `comment.received` webhooks as `comment.ad.id`) - the creative's `effective_object_story_id` (`{pageId}_{postId}` shape, Facebook side) - the creative's `effective_instagram_media_id` (Instagram side) - an Instagram media id an ad comment arrived on (`comment.platformPostId` of a `comment.received` carrying `comment.ad.id`), including the extra media Meta creates for placement variants  Any of these resolve to the same ad, so the caller doesn't need a translation step.  `creative.creativeFeatures` holds the stored requested settings, which do not confirm platform application.  ### Facebook ad dark posts  Meta gives an ad with per-placement assets one extra unpublished post per placement, and comments land on it. Meta exposes no link from that post to its ad.  - When exactly one ad on the Page, created before the dark post, carries the same copy as the post, the dark post id resolves to that ad. - Otherwise, when the id is a dark post Zernio has seen comments on and its Page is connected, the response is `ad: null` plus `darkPost`. It carries the Meta Ads account and the ad accounts running ads for that Page.  Read its comments with GET /v1/ads/{adId}/comments using the same id.  ### Status freshness  `status`, `configuredStatus`, `platformStatus`, `platformAdSetStatus` and `platformCampaignStatus` are the values Zernio last stored.  Background sync refreshes them, typically within 15 to 60 minutes (Google up to about 3 hours), and ended or long-paused objects may be refreshed less often.  Zernio's own status writes re-read the switches they change. A change made in the platform's own ads manager therefore shows up here only after the next sync.  Controllers that act on a switch should pass `live=true`. It reads the switches from the platform now, stores them, and returns `statusReadAt` (null when the read failed and the stored values were returned).  With `live=true` these are read live:  - the ad's own switch (`configuredStatus`) - its delivery status (`status`, `platformStatus`) - its ad set and campaign switches (`platformAdSetStatus`, `platformCampaignStatus`) - on TikTok, the creative TikTok holds now: `creative.body` (ad text), `creative.callToAction`, `creative.linkUrl` (landing page), `creative.videoId`, `creative.adFormat`, `creative.identityId`, `creative.identityType`, `creative.identityAuthorizedBcId` and, on a Spark ad, `creative.tiktokItemId`.  The TikTok creative comes from the same TikTok call as the switches. It replaces the stored values in the response only and is never stored. A key TikTok leaves empty keeps its stored value.  ### Meta ads that are not synced yet  Pass `accountId` with a Meta `platformAdId` to read an ad Zernio has not synced (for example one created in Ads Manager on an ad account reached only through a Facebook connection).  The ad is read live from Meta and mapped exactly like a synced row: name, `status`, `platformStatus`, `configuredStatus`, `platformAdSetId`, `platformCampaignId`, campaign and ad set names, budgets, and `creative` with its `id`, body, link, image and video.  It comes back with `synced: false`, no `id` (it has no Zernio row) and `statusReadAt` set to the time of the read. Synced ads answer `synced: true`.  Only a numeric id takes this path, so dark post ids (`{pageId}_{postId}`) keep the dark post lookup above. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Zernio `_id` (hex), Meta `platformAdId` (numeric), or one of the creative's effective story/media IDs. See description for details.  | [required] |
**live** | Option<**bool**> | Read the on/off switches live from the platform instead of returning synced values. See \"Status freshness\" in the operation description.  - The fresh values are stored (later reads return them too), and the response carries `statusReadAt`, the time of the read. - `GET /v1/ads/campaigns` needs `limit` of 20 or less, or it answers 400. - `GET /v1/ads/ad-sets` needs `campaignId`, or up to 20 ids in `adSetId`, or it answers 400. Its first 20 ad sets are read live. - For a whole Meta, Pinterest or TikTok ad account, use GET /v1/ads/accounts/live. - Where a read fails (credentials, platform error, no reader on that platform), stored values come back with `statusReadAt: null`.  **On GET /v1/ads/{adId} for a TikTok ad** the creative is read live too: ad text, call to action, landing page, video, format and identity, returned over the stored creative and never stored. See \"Status freshness\" in GET /v1/ads/{adId}.  **On X** the budget is read live too:  - GET /v1/ads/{adId}: `budget`, `adSetBudget`, `campaignBudget` and `budgetLevel` are the line item and campaign budgets X holds now (stored like the switches). - Ad set and campaign listings: `budget` is what that line item or campaign holds now (returned, not stored). A row whose budget the other level holds keeps its synced `budget`.  |  |[default to false]
**account_id** | Option<**String**> | Meta only. A Zernio connection id (Meta Ads or Facebook connection) used when `{adId}` is a Meta ad not in Zernio's synced store, e.g. an Ads Manager ad on an ad account reached only through a Facebook connection.  The ad is then read live from Meta through that connection, and the response carries `synced: false`. Ads Meta reports as DELETED are returned too, with their status.  Same rules as GET /v1/ads/campaigns/{campaignId}:  - Connection on a profile the API key cannot access: 404. - Ad on an ad account outside the connection's selected ad accounts: 403 `ad_account_not_selected`. - Id Meta cannot read through the connection, or not an ad (e.g. a campaign or ad set id): 404 `ad_not_found`. - Connection that is not Meta: 501.  Ignored when the ad is in the store (its own connection is used). Without it, an unsynced ad answers 404 `ad_not_found`. Writes (PUT, DELETE, status) still need the ad in the store.  |  |

### Return type

[**models::GetAd200Response**](getAd_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_campaign_details

> models::GetAdCampaignDetails200Response get_ad_campaign_details(campaign_id, account_id, fields)
Get live campaign details

Shows a Meta campaign's current settings straight from Meta, such as its objective, budget, bid strategy, schedule and delivery issues.  It reads one campaign live from Meta, returned verbatim, so a caller that knows a campaign id no longer has to page `GET /v1/ads/campaigns` to find it.  The default projection covers name, status, objective, buying type, bid strategy, budgets, spend cap, schedule and `issues_info`.  ### Fields and errors  - `fields` is a raw-passthrough override; an unknown field returns Meta's 400 message, followed by what to change. - A campaign the resolved connection cannot see comes back as Meta's own 400, not a 404. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Meta campaign id (platformCampaignId). | [required] |
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**fields** | Option<**String**> | Comma-separated Graph field override. Supports nested {} projections and Graph field modifiers. |  |

### Return type

[**models::GetAdCampaignDetails200Response**](getAdCampaignDetails_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_review

> models::GetAdReview200Response get_ad_review(ad_id, account_id)
Read the platform's review verdict for an ad

Shows whether the platform approved an ad, where it may not deliver, and every rejection reason, without re-enabling a paused ad.  It reads the ad's review verdict from the platform now, including every rejection reason with TikTok's suggestion and the piece of content it refers to. It is read-only, so it works on a paused ad without re-enabling it.  Supported on TikTok, Google and Meta. Other platforms return 501.  ### Google  Reads `ad_group_ad.policy_summary` live. `approvalStatus` and `reviewStatus` are Google's verbatim:  - `approvalStatus`: APPROVED, APPROVED_LIMITED, AREA_OF_INTEREST_ONLY, DISAPPROVED, UNKNOWN. - `reviewStatus`: REVIEW_IN_PROGRESS, REVIEWED, UNDER_APPEAL, ELIGIBLE_MAY_SERVE. - `approved`: true for the three approved statuses, false for DISAPPROVED, null otherwise.  `policyTopics` carries every policy topic entry with its `type` (PROHIBITED, LIMITED, ...) and Google's `evidences` and `constraints` verbatim. Each PROHIBITED topic is also listed in `rejections` (reason = the topic).  The `forbidden*` arrays are TikTok-only and always empty on Google.  ### Google Performance Max  A Performance Max \"ad\" is an asset group, which has no `policy_summary` of its own. Google reports the group's review through `asset_group.primary_status` and `primary_status_reasons`, and reviews each linked asset separately (`asset_group_asset.policy_summary`). The response maps both onto the same fields as other Google ads:  - `approvalStatus`: DISAPPROVED when the reasons include ASSET_GROUP_DISAPPROVED, UNDER_REVIEW for ASSET_GROUP_UNDER_REVIEW or a PENDING group, APPROVED_LIMITED for ASSET_GROUP_LIMITED or a LIMITED group, APPROVED for an ELIGIBLE group, null otherwise (for example a group that is not serving only because its campaign is paused or ended). - `reviewStatus`: REVIEW_IN_PROGRESS while the group or any linked asset is still in review, otherwise the least settled asset review status (UNDER_APPEAL, ELIGIBLE_MAY_SERVE, REVIEWED). - `policyTopics`: the policy topic entries of every linked asset. Each PROHIBITED topic is also listed in `rejections`. A disapproved group whose assets name no PROHIBITED topic gets one rejection with reason ASSET_GROUP_DISAPPROVED. - `assetGroup`: the group's `primaryStatus` and `primaryStatusReasons` verbatim, and each linked asset's own `approvalStatus`, `reviewStatus` and `policyTopics`. Removed asset links are left out.  ### Meta (Facebook and Instagram ads)  Reads the Ad's `ad_review_feedback`, `effective_status` and `issues_info` live.  - `reviewStatus`: Meta's `effective_status` verbatim (ACTIVE, PAUSED, PENDING_REVIEW, DISAPPROVED, PREAPPROVED, WITH_ISSUES, IN_PROCESS, ...). - `approved`: true for ACTIVE and PREAPPROVED, false for DISAPPROVED, null otherwise. - `reviewFeedback`: Meta's feedback verbatim, as `global` (reason -> explanation) and `placementSpecific` (placement -> reason -> explanation). - `issues`: Meta's `issues_info` verbatim.  Each global reason is listed in `rejections`, and so is each placement-specific reason, with that placement in its `forbiddenPlacements`. The review's `forbiddenPlacements` lists every placement with feedback.  `forbiddenAges`, `forbiddenLocations` and `forbiddenOperatingSystems` are always empty on Meta.  When Meta returns no feedback (usually an ad in review or approved everywhere), the status comes back with empty `rejections` and empty `reviewFeedback` maps. An ACTIVE ad rejected on one placement still carries that placement's feedback.  The `effective_status` read is also stored on the ad, so `GET /v1/ads/{adId}` returns it next. A deleted ad answers 404.  ### Meta ads that are not synced yet  Pass `accountId` with a Meta platform ad id that is not in Zernio's store to read its review live through that connection. The response then has `adId: null`, `synced: false`, and nothing is stored. Synced ads answer `synced: true`.  ### TikTok  TikTok uses `/ad/review_info/`. Use it alongside the ad's `platformStatus`:  - `AD_STATUS_AUDIT`: the ad is in review (maps to `status: pending_review`). - `AD_STATUS_AD_PRE_ONLINE`: it passed and is about to deliver (also maps to `status: pending_review`). - `AD_STATUS_AUDIT_DENY`: maps to `rejected`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Zernio ad id (24-char hex) or the platform ad id. | [required] |
**account_id** | Option<**String**> | Meta only. A Zernio connection id (Meta Ads or Facebook connection) used when `{adId}` is a Meta ad not in Zernio's synced store, e.g. an Ads Manager ad on an ad account reached only through a Facebook connection.  The ad is then read live from Meta through that connection, and the response carries `synced: false`. Ads Meta reports as DELETED are returned too, with their status.  Same rules as GET /v1/ads/campaigns/{campaignId}:  - Connection on a profile the API key cannot access: 404. - Ad on an ad account outside the connection's selected ad accounts: 403 `ad_account_not_selected`. - Id Meta cannot read through the connection, or not an ad (e.g. a campaign or ad set id): 404 `ad_not_found`. - Connection that is not Meta: 501.  Ignored when the ad is in the store (its own connection is used). Without it, an unsynced ad answers 404 `ad_not_found`. Writes (PUT, DELETE, status) still need the ad in the store.  |  |

### Return type

[**models::GetAdReview200Response**](getAdReview_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_set_details

> models::GetAdSetDetails200Response get_ad_set_details(ad_set_id, account_id, fields)
Get live ad-set details

Shows a Meta ad set's current settings straight from Meta, including its learning phase, budget, schedule and targeting.  The ad set is read live from Meta and returned verbatim. The default projection includes:  - `learning_stage_info`: learning-phase status, LEARNING / SUCCESS / FAIL / WAIVING. Meta omits its `status` key on paused ad sets. - delivery settings, budgets and schedule - dayparting (`adset_schedule`, `pacing_type`) - targeting  `fields` is a raw-passthrough override; an unknown field returns Meta's 400 message, followed by what to change. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Meta ad set id (platformAdSetId). | [required] |
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**fields** | Option<**String**> | Comma-separated Graph field override. Supports nested {} projections and Graph field modifiers, so a nested edge can be paged explicitly: without a .limit() modifier the expansion runs at the Meta default page size and the tail is dropped silently. |  |

### Return type

[**models::GetAdSetDetails200Response**](getAdSetDetails_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_set_targeting

> models::GetAdSetTargeting200Response get_ad_set_targeting(ad_set_id, platform)
Read an ad group's targeting and schedule

Shows a Reddit ad group's live targeting and schedule in the same shape PUT /v1/ads/ad-sets/{adSetId} takes, so you can prefill an editor.  It is read live from the platform on every call. Reddit, Amazon, Snapchat, LinkedIn and Apple Ads; every other platform returns 501.  ### How fields come back  - Location and interest names are resolved with Reddit's targeting taxonomy. When Reddit cannot resolve them the ids stand in as names, and a location that is not a two-letter country is listed under `regions`. - Excluded DMAs are listed under `excludedLocations.regions`, since excluded locations have no metro list. - Languages come back as lowercase ISO 639-1 codes. - On Reddit, targeting Zernio cannot edit (devices, platforms, carriers, automated expansion) is left out and kept on every edit.  ### Amazon  On Amazon it reads the ad group's live targets and negative targets in Amazon's own expression shape: `targeting` is `{ product, targets, negativeTargets }`, each target with `targetId`, `state`, `expressionType`, `expression` and `bid`. Keywords are read through `GET /v1/ads/keywords`. Editing Amazon targets is not available yet.  ### LinkedIn  On LinkedIn the ad set is the LinkedIn campaign. `targeting` comes back in the shape `PUT /v1/ads/{adId}` takes as `targeting` for any ad in the ad set, and sending it back leaves the campaign's targeting unchanged.  - Countries `countries` accepts come back as ISO codes. Every other location, including a country without a built-in code, comes back under `regions` as `{ key }` with the LinkedIn geo URN. Excluded locations map to `excludedLocations.countries` only when every one is such a country, otherwise they stay in `unmappedTargeting`. - Industries, company sizes, seniorities, job functions, job titles, skills, interests and behaviors come back as LinkedIn URNs, which an update takes as they are. - `ageMin` / `ageMax` cover LinkedIn's age buckets (no `ageMax` when the oldest bucket is included). `languages` are ISO 639-1 codes. `audienceInclude` / `audienceExclude` are ad segment ids, retargeting and list audiences alike. - Targeting the fields cannot rebuild exactly (other facets, OR groups that mix facets, an age span with a gap, profile locations) comes back verbatim under `unmappedTargeting` and is never in `targeting`. An update keeps it.  `creatives` lists the ad set's ads, each with `platformAdId` (usable as `{adId}`), its LinkedIn `status`, and `creative` in the shape `PUT /v1/ads/{adId}` takes.  `creative` is null for formats the creative update cannot rebuild (carousel, document, event, text, lead-gen and other ads). `imageUrl` and `videoUrl` are LinkedIn's signed download links, which expire: download the media before sending it back.  ### Apple Ads  On Apple Ads `targeting` is the ad group's `ageMin`, `ageMax`, `gender`, `regions`, `cities`, `devices`, `customerType` and `searchMatch`, in the shape `PUT /v1/ads/ad-sets/{adSetId}` takes them (`ageMin`, `ageMax`, `gender`, `regions` and `cities` in `targeting`, the rest in `platformSpecificData`).  `customerType` reads `custom` for a set Zernio cannot map to the campaign's app, such as the users of another app made in Apple Ads. `custom` cannot be sent back: leave `customerType` out of the update to keep it.  An ad group with no age bound reads 18 and 65. Its countries are the campaign's. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Reddit ad group ID, the LinkedIn campaign ID, or the Apple Ads ad group ID | [required] |
**platform** | Option<**String**> | Disambiguates when the same adSetId string exists on more than one connected platform. |  |

### Return type

[**models::GetAdSetTargeting200Response**](getAdSetTargeting_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_tree

> models::AdTreeResponse get_ad_tree(page, limit, source, platform, status, ad_account_id, page_id, account_id, profile_id, campaign_id, updated_since, search, from_date, to_date, has_delivery, min_spend, sort, time_increment, daily_level, compare, results, model, depth)
Get campaign tree

Shows your campaigns with their ad sets and ads nested inside, with spend and results rolled up at every level.  ### How it aggregates  Uses a two-stage aggregation: ads are grouped into ad sets, then ad sets into campaigns. Metrics are computed over an optional date range, then rolled up from ad level to ad set and campaign levels.  - Pagination is at the campaign level. - Ads without a campaign or ad set ID are grouped into synthetic \"Ungrouped\" buckets. - If no date range is provided, defaults to the last 90 days. Date range is capped at 730 days max.  ### How fresh the numbers are  The tree reads metrics Zernio stored, never the network live. Zernio re-reads each active ad account about once an hour: one read per ad account on Meta, LinkedIn, X, TikTok, Pinterest, Snapchat, Reddit and Amazon, one per customer on Google.  Microsoft, OpenAI and The Trade Desk are re-read ad by ad every 15 minutes. The scheduler checks every 15 minutes, so two hourly reads of an active ad account are normally at most about 75 minutes apart.  Each regular read covers the last 7 days, today's unfinished day included, and replaces the stored figures for those days with the network's latest totals.  Once a day Meta, Google, TikTok, LinkedIn, X, Pinterest, Reddit, Snapchat, Microsoft, OpenAI and The Trade Desk re-read 30 days instead, to pick up late conversions. Amazon only reads the 7 days.  A read that fails is retried after a growing delay (2, 4, 8 minutes and so on, up to about a day), picked up at the scheduler's next 15-minute check, instead of waiting for the next hourly slot.  Paused ads are re-read every 3 hours while they delivered in the last 7 days.  A tree page is cached for 90 seconds (send `Cache-Control: no-cache` to skip it; the list of campaigns it pages through stays cached up to 90 seconds either way). A status change made through Zernio clears the page cache.  The metrics behind a page are cached for 5 minutes, and an expired copy can answer while it refreshes.  `syncedAt` is the newest read among the page's ads (or a later metrics refresh of an ad account behind them), so some ads on a page can have older reads. The tree does not return each ad's own read time; `GET /v1/ads` does, as `lastSyncedAt`.  ### History  When an ad account connects, Zernio imports its last 90 days of metrics, so the metrics hold no data for days before that.  When `accountId` or `adAccountId` resolves to an ad account on Meta, Google, Microsoft, Pinterest, LinkedIn, Snapchat, Reddit, X, TikTok or OpenAI, a range reaching further back answers `202` with `backfillPending: true` and the covered part.  The older days are imported in the background; repeat the request until it returns 200. How far back: 730 days on Meta, Google, Microsoft, Pinterest, LinkedIn and Snapchat, 400 on Reddit and X, 365 on TikTok and 360 on OpenAI. Other platforms never return `202`.  ### Daily breakdown  Pass `timeIncrement=1` to also get a daily breakdown: each node gains a `daily[]` array of per-day metrics (same fields as the aggregated `metrics`) in the same call.  Use `dailyLevel` (`campaign` default, or `adset` / `ad`) to choose which levels carry the series. This replaces calling the tree once per day for per-campaign daily trends.  ### Deleted objects stay in the tree  Deleting an ad or a campaign is a soft delete: the Ad documents move to `status: cancelled` and are kept indefinitely. Their historical spend still counts toward the metrics of any date range they fall in. There is no pruning job and no retention window.  Pass `status=not_deleted` if your view should hide them, but do that after reading the totals, not before. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page** | Option<**i32**> | Page number (1-based) |  |[default to 1]
**limit** | Option<**i32**> | Campaigns per page |  |[default to 20]
**source** | Option<**String**> | `all` (default) returns both Zernio-created ads and those discovered from the platform's ad manager. Matches the web UI's default view. Pass `zernio` to restrict to isExternal=false only. Status is NOT filtered by default; use the `status` param for that. |  |[default to all]
**platform** | Option<**String**> | A content name filters that platform only. An ads connection name covers all its rows: metaads matches facebook and instagram. |  |
**status** | Option<**String**> | Filter by derived campaign status (post-aggregation). `not_deleted` keeps every status except `cancelled`. |  |
**ad_account_id** | Option<**String**> | One or more platform ad account IDs to scope the tree to (agency profiles connect a whole Business Manager, but a team usually cares about a subset).  - Comma-separate for multiple (`?adAccountId=act_1,act_2,act_3`); a single value keeps its old shape. - Max 50 accounts per request. - The plural aliases `adAccountIds` and `platformAdAccountIds` are rejected with a 400, so they cannot silently return the unfiltered fleet. |  |
**page_id** | Option<**String**> | Meta only: Facebook Page ID. Prunes the tree to ads whose creative is backed by this Page: campaigns and ad sets with no ad on the Page drop out, and rolled-up metrics cover only the Page's ads. Mirrors the same filter on /v1/ads and /v1/ads/campaigns. |  |
**account_id** | Option<**String**> | Account ID |  |
**profile_id** | Option<**String**> | Profile ID |  |
**campaign_id** | Option<**String**> | Restrict the tree to one or more campaigns by platform campaign id (the id the platform assigns, e.g. Meta's numeric campaign id). Comma-separate up to 100 ids (`?campaignId=123,456`).  Filters the campaign set itself, so it works regardless of account size and pagination. Use it when you already hold campaign ids (e.g. from an `ad.status_changed` webhook) instead of paging the whole tree. |  |
**updated_since** | Option<**String**> | Returns only campaigns with a change stored since this time (ISO 8601 with offset, e.g. `2026-09-30T10:00:00Z`). Each matching campaign comes back whole (every ad set and ad).  - A change is a new ad, or a change to any ad's status, review status, name, budget or creative. - Metrics are not a change: to refresh numbers, filter with `hasDelivery=true` and a date range instead. - Combines with every other filter (with `hasDelivery`/`minSpend` a campaign must match both). |  |
**search** | Option<**String**> | Case-insensitive substring match on campaign, ad set and ad names (`_`, `%` and spaces match literally), or an exact platform campaign, ad set or ad id.  - A campaign whose name matches returns with all its ad sets and ads. - A match on an ad set or ad name returns only the matching branch. - Filters the campaign set itself, so `pagination.total` counts only matching campaigns. |  |
**from_date** | Option<**String**> | Start of the METRICS date range (YYYY-MM-DD). On its own it affects only the spend/impression numbers overlaid on each node, not which campaigns are returned. Pass `hasDelivery` or `minSpend` to also filter the campaign set to this window. Defaults to 90 days ago. |  |
**to_date** | Option<**String**> | End of metrics date range (YYYY-MM-DD). Defaults to today. Max 730-day range. |  |
**has_delivery** | Option<**bool**> | Return only campaigns that delivered between `fromDate` and `toDate`: spend above zero, or impressions served at zero spend.  Unlike `status`, which reads a campaign's CURRENT state, this filters on what happened inside the window, so a campaign that spent then and is paused today is still returned. It filters the campaign set itself, so `pagination.total` counts only matching campaigns. |  |
**min_spend** | Option<**f64**> | Return only campaigns whose spend between `fromDate` and `toDate` reaches this amount. Expressed in each campaign's OWN currency (the `currency` field on the campaign node): spend is stored per ad account in its native currency and one response can span several. Implies `hasDelivery`; `minSpend=0` applies no filter. |  |
**sort** | Option<**String**> | Campaign order. `newest` (default) / `oldest`: by the newest ad's createdAt. `spend_*`: by spend in the date range. `results_*` / `cost_per_result_*`: by results, or spend per result, for each campaign's objective (reach summed across its ads); no-result campaigns end a cost order. |  |[default to newest]
**time_increment** | Option<**i32**> | Set to `1` to also return a daily breakdown (mirrors Meta Insights' `time_increment=1`). Only `1` (daily) is supported. See `dailyLevel` to control which levels carry it.  Each node gains a `daily[]` array of per-day metrics (same fields as the aggregated `metrics`) next to the range total, so you get per-entity daily trends in ONE call instead of one tree call per day.  The daily series covers the same date range and source data as `metrics`, except `reach` on Meta and TikTok: the range total is the platform's de-duplicated value, so daily reach does not sum to it. |  |
**daily_level** | Option<**String**> | Which tree levels get the `daily[]` series when `timeIncrement=1`. Ignored when `timeIncrement` is unset.  - `campaign` (default): on campaign nodes only. The common per-campaign-trend case, and the smallest payload. - `adset`: on ad sets too. - `ad`: on every ad in `ads[]` as well. Heaviest (a long range × up to 100 ads per ad set); scope with `campaignId` to keep responses small. |  |[default to campaign]
**compare** | Option<**String**> | Set to `previous` to also read the period of the same length that ends the day before `fromDate`. Every campaign, ad set and ad gains `previousMetrics` (same fields as `metrics`) and the response gains `previousRange`, so a table can show the change against the previous period in one call. |  |
**results** | Option<**bool**> | Set to `true` to add your own results (see [Campaign results](/guides/campaign-results)): every campaign gains `results`, the values you sent for the range plus each formula they allow, and the response gains `resultMetrics` to label them. |  |
**model** | Option<**String**> | With `results=true`: the attribution model your stored sales and leads count under in `results`. Uploaded values are the same under every model. |  |[default to last_click]
**depth** | Option<**String**> | How deep the tree goes. Metrics always roll up over every ad, whatever the depth.  - `ad` (default): campaigns, their ad sets and each ad set's ads. - `adset`: campaigns and ad sets; every `ads[]` is empty and `adCount` still counts the ads. - `campaign`: campaigns only; every `adSets[]` is empty and `adSetCount` / `adCount` still count them. |  |[default to ad]

### Return type

[**models::AdTreeResponse**](AdTreeResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ads_timeline

> models::AdsTimelineResponse get_ads_timeline(account_id, ad_account_id, from_date, to_date, platform, breakdown, compare)
Get daily account metrics

Returns an ads account's spend, results and other metrics day by day, ready for a daily performance chart.  The result is a single time series of daily aggregate metrics across all ads in a SocialAccount: one row per calendar day and currency in the requested range (one row per day unless the account's ad accounts bill in different currencies).  Use this for dashboards that draw a daily-spend or daily-conversions chart, instead of calling `/v1/ads/tree` once per day.  ### Parameters  - `accountId` is required. The lookup is sibling-expanded, so passing the `metaads` ID also includes ads under the linked `facebook` / `instagram` posting account (and vice-versa), the same convention as `/v1/ads/tree` and `/v1/ads`. - Without `adAccountId` the timeline sums only the ad accounts the connection reaches: its `scopedAdAccountIds` when it selects some, every reachable one otherwise. - Date range defaults to the last 90 days. Capped at 730 days. - With adAccountId set to a Google customer id this is the customer-level performance report (clicks, cost, impressions, conversions, all conversions per day).  ### History  When an ad account connects, Zernio imports its last 90 days of metrics, so `rows` hold no data for days before that.  When `accountId` or `adAccountId` resolves to an ad account on Meta, Google, Microsoft, Pinterest, LinkedIn, Snapchat, Reddit, X, TikTok or OpenAI, a range reaching further back answers `202` with `backfillPending: true` and the covered part. The older days are imported in the background; repeat the request until it returns 200.  How far back: 730 days on Meta, Google, Microsoft, Pinterest, LinkedIn and Snapchat, 400 on Reddit and X, 365 on TikTok and 360 on OpenAI. Other platforms never return `202`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Account ID. Sibling-expanded to its linked posting↔ads pair. An id that does not exist or sits on a profile the API key cannot reach answers 404 (code: account_not_found). | [required] |
**ad_account_id** | Option<**String**> | Optional platform-native ad account ID (e.g. Meta `act_…`, TikTok advertiser ID). Use when the connection wraps multiple platform ad accounts and the chart should show one only. Note: rows ingested before 2026-05-13 don't carry this column; the recurring 7-day re-sync repopulates them naturally. |  |
**from_date** | Option<**String**> | Inclusive start of metrics range (YYYY-MM-DD). Defaults to 90 days ago. |  |
**to_date** | Option<**String**> | Inclusive end of metrics range (YYYY-MM-DD). Defaults to today. Max 730-day range. |  |
**platform** | Option<**String**> | Restrict to one platform. |  |
**breakdown** | Option<**String**> | Set to `adAccount` to keep one row per day and platform ad account, each carrying its `adAccountId`, instead of one row per day and currency. Two connections that reach the same ad account both return it: add their timelines per `adAccountId` to count it once. |  |
**compare** | Option<**String**> | Set to `previous` to also return `previousRows` for the period of the same length that ends the day before `fromDate`, with that period as `previousRange`. Needs a `fromDate` (sent or defaulted); `toDate` alone answers 400. |  |

### Return type

[**models::AdsTimelineResponse**](AdsTimelineResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_campaign_ad_schedule

> models::GetCampaignAdSchedule200Response get_campaign_ad_schedule(campaign_id, platform, include_performance, window_days, from_date, to_date)
Read a campaign's ad schedule (dayparting)

Shows the days and hours a Google campaign runs and its bid adjustments, optionally with performance by day and hour.  The windows a Google campaign serves in, with the bid modifier on each, plus the criterion ids Google minted for them.  An EMPTY `schedule` is meaningful and is not a failed lookup: Google has no \"all day\" criterion, so a campaign with no ad schedule serves around the clock. `servesAroundTheClock` states that explicitly.  Set `includePerformance=true` to also get delivery split by day of week and by hour, which is the evidence for deciding what the schedule should be. It is one extra Google call segmented by both dimensions at once, so the two views always agree.  Google Ads only. The response carries `cachedAt` and `stale`, set when a quota-exhausted call falls back to the last-good copy instead of a live read. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Numeric Google platform campaign id. | [required] |
**platform** | Option<**String**> | Disambiguates the campaign id when the connection spans platforms. |  |
**include_performance** | Option<**bool**> | Also return delivery by day of week and by hour. Costs one extra Google call. |  |
**window_days** | Option<**i32**> | Trailing window for the performance split. Ignored when fromDate and toDate are both given. |  |[default to 30]
**from_date** | Option<**String**> | Start of an explicit performance range (YYYY-MM-DD). Use together with toDate. |  |
**to_date** | Option<**String**> | End of an explicit performance range (YYYY-MM-DD). Must be on or after fromDate. |  |

### Return type

[**models::GetCampaignAdSchedule200Response**](getCampaignAdSchedule_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_campaign_bidding

> models::GetCampaignBidding200Response get_campaign_bidding(campaign_id, account_id, platform, ad_account_id, customer_id)
Read a campaign's current bidding

Shows a Google campaign's current bidding strategy and targets, ready to prefill an edit.  Reads the campaign's bidding strategy on Google, cached for the quota window, for pre-filling the bid strategy block before a PUT to /v1/ads/campaigns/{campaignId}.  Google Ads only. `platform` is required and rejected when it is anything else, since a `campaignId` is not globally unique.  The response carries `cachedAt` and `stale`, set when a quota-exhausted call falls back to the last-good copy instead of a live read.  ### Strategy mapping  Maps Google's bidding strategy onto the same triplet PUT accepts:  - `LOWEST_COST_WITHOUT_CAP`: Maximize Conversions, no target - `COST_CAP` + `bidAmount`: Target CPA - `LOWEST_COST_WITH_MIN_ROAS` + `roasAverageFloor`: Target ROAS - `LOWEST_COST_WITH_MIN_ROAS` without `roasAverageFloor`: Maximize Conversion Value with no target ROAS - `LOWEST_COST_WITH_BID_CAP` + `bidAmount`: Maximize Clicks with a CPC ceiling - `LOWEST_COST_WITH_BID_CAP` without `bidAmount`: Maximize Clicks with no CPC ceiling  A campaign on a portfolio strategy returns `portfolio` (id + name) and `bidSpec.portfolioBidStrategyId` instead of the triplet.  Anything else (Manual CPC, Target Impression Share, ...) returns `bidSpec: null`; show `biddingStrategyType` as-is. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Numeric Google platform campaign id. | [required] |
**account_id** | **String** | Zernio Google Ads SocialAccount id: resolves the customer id + refresh token. | [required] |
**platform** | **String** | Required: campaign IDs are not globally unique. Only \"google\" is supported today. | [required] |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple Google Ads accounts; optional (and inferred) when it has only one. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |

### Return type

[**models::GetCampaignBidding200Response**](getCampaignBidding_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_campaign_conversion_goals

> models::GetCampaignConversionGoals200Response get_campaign_conversion_goals(campaign_id)
Get campaign conversion goals

Shows which conversion goals a Google campaign bids on, and whether it follows the account defaults or uses its own or a custom goal.  A Google campaign's conversion goals (CampaignConversionGoal, `biddable` per category and origin) and its goal config (ConversionGoalCampaignConfig): `goalConfigLevel` CUSTOMER means the campaign follows the account-default goals, CAMPAIGN means it uses its own goals or `customConversionGoalId`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google campaign id | [required] |

### Return type

[**models::GetCampaignConversionGoals200Response**](getCampaignConversionGoals_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_campaign_targeting

> models::GetCampaignTargeting200Response get_campaign_targeting(campaign_id, platform)
Read a Google campaign's device, location, excluded location, language, and user list targeting

Shows a Google campaign's device, location, excluded location, language and user list targeting, with its audience mode, so you can build an editor for it.  Google Ads compliance requires geo, language, budget, and bidding targeting set at creation to stay editable afterwards. This reads the campaign state so an integrator can build an editor around it.  - Cached for the quota window (10 minutes fresh, up to 7 days last-good), not always a live read. - Google only; every other platform returns 501.  ### Devices  `devices` lists the device criteria the campaign carries, which depends on its channel:  - Search campaigns have MOBILE, DESKTOP and TABLET. - Display campaigns also have CONNECTED_TV.  `bidModifier` is Google's bid adjustment for that device: `null` when it has none, and `0` when the device is switched off. `included` is false for exactly that case.  ### Locations  `excludedLocations` lists the campaign's negative location criteria (the places it never serves in).  `locations` still lists every location criterion, each flagged with `negative`, so a client reading the targeted set filters `negative: false`.  ### Audience mode  `audienceMode` says how the included user lists act:  - `observation` (Google's \"bid only\"): they only adjust bids, and the campaign keeps its reach. - `targeting`: the campaign shows only to people on them. - `null`: the campaign has no audience setting.  `audienceModeEditable` is false on campaign types that have no such setting. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google platform campaign ID | [required] |
**platform** | Option<**String**> | Disambiguates when the same campaignId string exists on more than one connected platform. |  |

### Return type

[**models::GetCampaignTargeting200Response**](getCampaignTargeting_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_google_asset_group

> models::GetGoogleAssetGroup200Response get_google_asset_group(campaign_id, asset_group_id)
Get a Performance Max asset group

Shows one Performance Max asset group with its linked assets, ad strength, status and product targeting tree.  One asset group with its linked assets, ad strength, primary status and listing-group tree. Uses a 10-minute cache, served stale when Google quota is exhausted; any write below clears it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google Ads campaign id. | [required] |
**asset_group_id** | **String** | Google asset group id. | [required] |

### Return type

[**models::GetGoogleAssetGroup200Response**](getGoogleAssetGroup_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_tik_tok_smart_plus_ad_review

> models::GetTikTokSmartPlusAdReview200Response get_tik_tok_smart_plus_ad_review(ad_id)
Review status of each creative in a TikTok Smart+ ad

Shows which Spark post, video or carousel of an Upgraded Smart+ ad TikTok approved or rejected, with every rejection reason, keyed by the TikTok post id for a Spark post.  It reads TikTok's `/smart_plus/ad/review_info/` live (read-only, works on a paused ad) for the Smart+ ad that holds `adId`. It returns the ad-level verdict plus one entry per creative.  ### Which ad is read  `adId` may be the Smart+ ad itself or any creative of it synced as its own ad. Zernio finds the Smart+ ad in the ad's ad group through `/smart_plus/ad/get/`, and uses the ad group's only Smart+ ad when no creative list names the ad.  ### Creative fields  `materialType`, `tiktokItemId`, `videoId`, `name` and `operationStatus` come from the Smart+ ad's `creative_list`. Some entries come back with the review verdict and null descriptive fields:  - creatives TikTok added on its own, which it leaves out of that list (creator content, authorized TikTok posts, Creative Library content) - each image of a carousel, which TikTok lists under its own material id  TikTok returns no review timestamp; `readAt` is when Zernio read it.  ### Quota and caching  TikTok's review endpoint has a strict quota of its own (TikTok documents neither the quota nor its scope). One TikTok call reads the review of the live Smart+ ads of the ad group, up to 50 creatives in total (TikTok refuses more).  Each review is stored per connection, advertiser and Smart+ ad. A review read in the last 10 minutes is served from the store, so sibling ads are answered without a TikTok call and `readAt` can be up to 10 minutes old. An older one is read again.  Read reviews when you need them instead of sweeping every ad on a loop.  ### Over quota  When TikTok answers over quota, Zernio returns 429. It then answers 429 for that advertiser and connection without calling TikTok:  - for about 60 seconds at first - then 120, and up to 240, while TikTok keeps refusing - about 60 again after a successful call  Each pause has up to 10% of random jitter, with the time left as `Retry-After`. Reviews read in the last 10 minutes are still served. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Zernio ad id (24-char hex) or the TikTok ad id: the Smart+ ad id or the ad id of one of its creatives. | [required] |

### Return type

[**models::GetTikTokSmartPlusAdReview200Response**](getTikTokSmartPlusAdReview_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_campaigns

> models::ListAdCampaigns200Response list_ad_campaigns(include_empty, page, limit, source, platform, status, ad_account_id, campaign_id, page_id, account_id, profile_id, from_date, to_date, has_delivery, min_spend, include_metrics, live)
List campaigns

Lists your campaigns with spend, impressions and clicks summed across their ads, plus each campaign's status and budget.  Campaigns are virtual aggregations over ad documents grouped by platform campaign ID. Metrics (spend, impressions, clicks, etc.) are summed across all ads in each campaign.  Campaign status is derived from child ad statuses: active > pending_review > paused > error > completed > cancelled > rejected.  Google campaign budgets include amountMicros, explicitlyShared, resourceName and deliveryMethod after the next successful sync. This endpoint does not fetch Google live.  **Status freshness.** `status`, `configuredStatus`, `platformStatus`, `platformAdSetStatus` and `platformCampaignStatus` are the values Zernio last stored.  Background sync refreshes them, typically within 15 to 60 minutes (Google up to about 3 hours), and ended or long-paused objects may be refreshed less often.  Zernio's own status writes re-read the switches they change. A change made in the platform's own ads manager therefore shows up here only after the next sync.  ### Live status reads  Controllers that act on a switch should pass `live=true`. It reads the switches from the platform now, stores them, and returns `statusReadAt` (null when the read failed and the stored values were returned).  - `live=true` needs `limit` of 20 or less. - Each returned campaign's own switch (`platformCampaignStatus`) is read live. - Live reads cover TikTok, Meta, Google, OpenAI and Reddit. - The rolled-up `status` is not re-derived by a live read.  **Budgets here are SYNCED**, never read live, including with `live=true`. To read the current budgets (and status) of every campaign and ad set of a Meta, Pinterest or TikTok ad account live in one call, for example as a pre-write spend gate, use GET /v1/ads/accounts/live. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**include_empty** | Option<**bool**> | Set true to also list campaigns with ZERO ads, on every ads network, with `adCount: 0` and zeroed metrics. They come from the campaigns each network's sync stores and those created through Zernio.  Campaign reads aggregate over ads, so such campaigns are normally invisible. The two-step create (campaign, then ads via `existingCampaignId`) leaves one behind whenever the network rejects the ad step.  At most 500 campaigns with zero ads are added: the newest by the platform's creation date first, then those without one (most Google, Microsoft Ads and OpenAI campaigns), newest stored in Zernio first.  In the answer they sort with the others by spend, so they come after every campaign that spent in the range.  `pageId` matches none of them, since a campaign with no ads has no Page. With a delivery filter (`hasDelivery=true`, or `minSpend` above 0), only campaigns that delivered in the range stay.  |  |
**page** | Option<**i32**> | Page number (1-based) |  |[default to 1]
**limit** | Option<**i32**> | Campaigns per page, at most 100. With `live=true` at most 20: a higher value answers 400, so use `page` for more. |  |[default to 20]
**source** | Option<**String**> | `all` (default) returns both Zernio-created ads and those discovered from the platform's ad manager. Matches the web UI's default view. Pass `zernio` to restrict to isExternal=false only. Status is NOT filtered by default; use the `status` param for that. |  |[default to all]
**platform** | Option<**String**> | A content name filters that platform only. An ads connection name covers all its rows: metaads matches facebook and instagram. |  |
**status** | Option<**String**> | Filter by derived campaign status (post-aggregation). `not_deleted` keeps every status except `cancelled`. |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (e.g. act_123 for Meta) |  |
**campaign_id** | Option<**String**> | Platform campaign ID (the `platformCampaignId` on each returned campaign), or up to 100 comma-separated (`?campaignId=123,456`). Returns only those campaigns, or an empty list when none is visible to the caller. Same list format as on /v1/ads/tree. |  |
**page_id** | Option<**String**> | Meta only: Facebook Page ID. Campaigns have no Page of their own, so this keeps campaigns having at least one ad backed by this Page, with adCount and metrics computed over those ads only. Mirrors the same filter on /v1/ads and /v1/ads/tree. |  |
**account_id** | Option<**String**> | Account ID |  |
**profile_id** | Option<**String**> | Profile ID |  |
**from_date** | Option<**String**> | Start of metrics date range (YYYY-MM-DD, inclusive). Defaults to 90 days ago when both date params are omitted. |  |
**to_date** | Option<**String**> | End of metrics date range (YYYY-MM-DD, inclusive). Defaults to today. Max 730-day range. |  |
**has_delivery** | Option<**bool**> | Return only campaigns that delivered between `fromDate` and `toDate`: spend above zero, or impressions served at zero spend.  Unlike `status`, which reads a campaign's CURRENT state, this filters on what happened inside the window. It filters the campaign set itself, so `pagination.total` counts only matching campaigns. Mirrors the same filter on /v1/ads/tree. |  |
**min_spend** | Option<**f64**> | Return only campaigns whose spend between `fromDate` and `toDate` reaches this amount, in each campaign's OWN currency (the `currency` field on the campaign). Implies `hasDelivery`; `minSpend=0` applies no filter. Mirrors the same filter on /v1/ads/tree. |  |
**include_metrics** | Option<**bool**> | Set `false` to skip metrics: no `metrics` field, no metrics read, no reach overlay. Campaigns then sort by their newest ad's creation date, newest first; one with no ads (`includeEmpty`) by its own platform creation date, undated last. A delivery filter (`hasDelivery=true`, or `minSpend` above 0) answers 400. |  |[default to true]
**live** | Option<**bool**> | Read the on/off switches live from the platform instead of returning synced values. See \"Status freshness\" in the operation description.  - The fresh values are stored (later reads return them too), and the response carries `statusReadAt`, the time of the read. - `GET /v1/ads/campaigns` needs `limit` of 20 or less, or it answers 400. - `GET /v1/ads/ad-sets` needs `campaignId`, or up to 20 ids in `adSetId`, or it answers 400. Its first 20 ad sets are read live. - For a whole Meta, Pinterest or TikTok ad account, use GET /v1/ads/accounts/live. - Where a read fails (credentials, platform error, no reader on that platform), stored values come back with `statusReadAt: null`.  **On GET /v1/ads/{adId} for a TikTok ad** the creative is read live too: ad text, call to action, landing page, video, format and identity, returned over the stored creative and never stored. See \"Status freshness\" in GET /v1/ads/{adId}.  **On X** the budget is read live too:  - GET /v1/ads/{adId}: `budget`, `adSetBudget`, `campaignBudget` and `budgetLevel` are the line item and campaign budgets X holds now (stored like the switches). - Ad set and campaign listings: `budget` is what that line item or campaign holds now (returned, not stored). A row whose budget the other level holds keeps its synced `budget`.  |  |[default to false]

### Return type

[**models::ListAdCampaigns200Response**](listAdCampaigns_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_group_assets

> models::ListAdGroupAssets200Response list_ad_group_assets(ad_set_id, account_id, ad_account_id, customer_id)
List ad-group assets

Lists the sitelinks, callouts, snippets and images attached directly to a Google ad group, not those inherited from the campaign or account.  Fresh reads are cached for 10 minutes; exhausted quota may return the last successful read with stale=true. Inherited assets are not included. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Numeric Google platform id. | [required] |
**account_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |

### Return type

[**models::ListAdGroupAssets200Response**](listAdGroupAssets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_keywords

> models::ListAdKeywords200Response list_ad_keywords(page, limit, account_id, ad_account_id, profile_id, campaign_id, ad_set_id, status, match_type, negative, search)
List Search keywords

Lists the keywords and negative keywords in your Google Search, Amazon Ads and Apple Ads ad groups.  Returns the Google Search keyword criteria (positive and negative) synced from connected Google Ads accounts, one row per ad-group keyword.  On Google, campaign-level negative keywords are not included; only ad-group-level criteria are.  ### Freshness  Keywords are refreshed about once a day per Google Ads customer (the keyword sweep rides the ads discovery pass on a slower slot). So keywords added on Google can take up to a day to appear.  - A customer synced for the first time is populated on the next discovery pass rather than waiting for its daily slot. - Connecting an account or triggering a manual sync refreshes it immediately.  ### Amazon  Amazon Sponsored Products and Sponsored Brands keywords and ad group negatives are listed too (`platform: amazon`), refreshed about every six hours with their trailing 30-day metrics from the targeting reports. `resourceName` is `{adGroupId}~{keywordId}` there. Campaign-level negatives are under `GET /v1/ads/campaigns/{campaignId}/negative-keywords`.  ### Apple Ads  Apple Ads keywords, ad group negatives and campaign negatives are listed too (`platform: apple`; a campaign negative has an empty `adSetId`), with their trailing 30-day metrics from Apple's keyword report: `clicks` are taps and `conversions` installs. `cpcBid` is the keyword's own max CPT, or null when it bids its ad group's. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page** | Option<**i32**> | Page number (1-based) |  |[default to 1]
**limit** | Option<**i32**> |  |  |[default to 50]
**account_id** | Option<**String**> | Account ID |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, Amazon profile ID or Apple Ads ad account ID). Mirrors the same filter on /v1/ads. |  |
**profile_id** | Option<**String**> | Profile ID |  |
**campaign_id** | Option<**String**> | Platform campaign ID |  |
**ad_set_id** | Option<**String**> | Platform ad group ID (Google ad group) |  |
**status** | Option<**String**> | Keyword criterion status |  |
**match_type** | Option<**String**> | Accepted in any case. |  |
**negative** | Option<**bool**> | true = negative keywords only, false = positive only. Omit for both. |  |
**search** | Option<**String**> | Case-insensitive substring match on the keyword text |  |

### Return type

[**models::ListAdKeywords200Response**](listAdKeywords_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_sets

> models::ListAdSets200Response list_ad_sets(account_id, ad_account_id, campaign_id, ad_set_id, platform, status, page, limit, live, view)
List ad sets

Lists ad sets (ad groups on Google) with their targeting, bidding and optimization settings, optionally for one campaign.  Returns the ad sets (Google ad groups) synced for the connection, optionally filtered by platform and campaignId.  It reads the `ad_sets` table directly, independent of the `ads` rollup GET /v1/ads/tree uses. So a newly created standalone ad group with no ad yet (POST /v1/ads/ad-sets, Google only) is visible here. It stays invisible in the tree until an ad joins it via `adSetId` on POST /v1/ads/create.  ### Paging  Rows come newest first (by platform creation time, then id, so pages never overlap), 500 per page unless `limit` says otherwise. `pagination.total` counts every matching ad set and `page` reaches the rest.  ### Synced config  **This list is SYNCED, not live** (refreshed by background sync, see below). Each row also carries the ad set's config: `targeting`, `bidStrategy`, `bidAmount`, `optimizationGoal`, `billingEvent`, `promotedObject`.  So `?accountId=...&adAccountId=act_...` returns the config of every ad set of an ad account in one call, without a `campaignId`.  To read the budgets and status of every campaign and ad set of a Meta, Pinterest or TikTok ad account LIVE in one call (on Meta also targeting, promoted object and bid strategy), for example as a pre-write spend gate, use GET /v1/ads/accounts/live instead.  ### Status freshness  `status`, `configuredStatus`, `platformStatus`, `platformAdSetStatus` and `platformCampaignStatus` are the values Zernio last stored.  Background sync refreshes them, typically within 15 to 60 minutes (Google up to about 3 hours). Ended or long-paused objects may be refreshed less often. Zernio's own status writes re-read the switches they change.  A change made in the platform's own ads manager therefore shows up here only after the next sync.  ### Live reads (`live=true`)  Controllers that act on a switch should pass `live=true`. It reads the switches from the platform now, stores them, and returns `statusReadAt` (null when the read failed and the stored values were returned).  - `live=true` needs a `campaignId` or `adSetId` filter. - `live=true` takes at most 20 `adSetId` values: more answers 400. - Each listed ad set's own switch (`platformAdSetStatus`) is read live for the first 20 rows of the page. Later rows keep their synced value with `statusReadAt: null`. - To read more ad sets live, page with `limit=20`. - Live reads cover TikTok, Meta, Google, OpenAI and Reddit. - The rolled-up `status` is not re-derived by a live read.  ### TikTok live reads  On TikTok the same live read also returns the ad group's applied `optimizationGoal` and `billingEvent`, as TikTok's adgroup/get reports them. So you can verify the goal TikTok applied rather than the one you requested.  It also returns `nativeSettings`: a fixed subset of TikTok's own adgroup/get record for the ad group, with TikTok's own values, read in that same call. It covers budget, budget_mode, schedule, placements, locations, ages, gender, languages, interests, actions, audiences and exclusions, plus the advertiser's currency and timezone.  TikTok's `schedule_start_time` / `schedule_end_time` are UTC wall clocks (\"YYYY-MM-DD HH:MM:SS\", no offset); Ads Manager displays them in `advertiser_timezone`.  `configReadAt` says when it was read. It is null on every row whose native settings were not read now, so never treat a null as a match.  These are read, not retained create payloads, and are not stored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | Option<**String**> | Account ID |  |
**ad_account_id** | Option<**String**> | Platform ad account id (Meta act_<n>). Lists every synced ad set of that ad account; no campaignId needed. |  |
**campaign_id** | Option<**String**> | Platform campaign ID |  |
**ad_set_id** | Option<**String**> | Platform ad set ID, or up to 100 comma-separated (`?adSetId=123,456`). With `live=true` at most 20: more answer 400. |  |
**platform** | Option<**String**> | A content name filters that platform only. An ads connection name covers all its rows: metaads matches facebook and instagram. |  |
**status** | Option<[**AdStatus**](AdStatus.md)> | Filter by the ad set's stored `status`, the value each row returns. A live read does not change it. Rows whose `status` is null match no filter. |  |
**page** | Option<**i32**> |  |  |[default to 1]
**limit** | Option<**i32**> | Ad sets per page, at most 500. With `live=true` only the first 20 of each page are read live: use `limit=20` and `page` to reach the rest. |  |[default to 500]
**live** | Option<**bool**> | Read the on/off switches live from the platform instead of returning synced values. See \"Status freshness\" in the operation description.  - The fresh values are stored (later reads return them too), and the response carries `statusReadAt`, the time of the read. - `GET /v1/ads/campaigns` needs `limit` of 20 or less, or it answers 400. - `GET /v1/ads/ad-sets` needs `campaignId`, or up to 20 ids in `adSetId`, or it answers 400. Its first 20 ad sets are read live. - For a whole Meta, Pinterest or TikTok ad account, use GET /v1/ads/accounts/live. - Where a read fails (credentials, platform error, no reader on that platform), stored values come back with `statusReadAt: null`.  **On GET /v1/ads/{adId} for a TikTok ad** the creative is read live too: ad text, call to action, landing page, video, format and identity, returned over the stored creative and never stored. See \"Status freshness\" in GET /v1/ads/{adId}.  **On X** the budget is read live too:  - GET /v1/ads/{adId}: `budget`, `adSetBudget`, `campaignBudget` and `budgetLevel` are the line item and campaign budgets X holds now (stored like the switches). - Ad set and campaign listings: `budget` is what that line item or campaign holds now (returned, not stored). A row whose budget the other level holds keeps its synced `budget`.  |  |[default to false]
**view** | Option<**String**> | `full` returns every field. `summary` leaves `targeting` out of each ad set, which is most of a row's size; read one ad set's targeting with `adSetId` and `view=full`. |  |[default to full]

### Return type

[**models::ListAdSets200Response**](listAdSets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ads

> models::AdsListResponse list_ads(page, limit, source, status, platform, account_id, ad_account_id, page_id, profile_id, campaign_id, ad_set_id, platform_ad_id, effective_object_story_id, effective_instagram_media_id, from_date, to_date, view, include_metrics)
List ads

Lists your ads with their performance over a date range, including ads created directly in each platform's ads manager.  Returns a paginated list of ads with metrics computed over an optional date range. Use source=all to include externally-synced ads from platform ad managers.  If no date range is provided, it defaults to the last 90 days. The date range is capped at 730 days max.  ### History  When an ad account connects, Zernio imports its last 90 days of metrics, so the metrics hold no data for days before that.  When `accountId` or `adAccountId` resolves to an ad account on Meta, Google, Microsoft, Pinterest, LinkedIn, Snapchat, Reddit, X, TikTok or OpenAI, a range reaching further back answers `202` with `backfillPending: true` and the covered part. The older days are imported in the background; repeat the request until it returns 200.  How far back: 730 days on Meta, Google, Microsoft, Pinterest, LinkedIn and Snapchat, 400 on Reddit and X, 365 on TikTok and 360 on OpenAI. Other platforms never return `202`.  ### Finding the ad behind a comment  To find the Zernio ad behind a comment you see in Meta Business Manager:  1. Filter by platformAdId (the Meta ad ID), effectiveObjectStoryId (Facebook), or effectiveInstagramMediaId (Instagram). Those are the post/media the ad's engagement lives on, and are also returned on each ad's `creative` object. 2. Call GET /v1/ads/{adId}/comments with the returned ad id. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page** | Option<**i32**> | Page number (1-based) |  |[default to 1]
**limit** | Option<**i32**> |  |  |[default to 50]
**source** | Option<**String**> | all (default) = Zernio-created + platform-discovered ads. zernio = restrict to Zernio-created only. |  |[default to all]
**status** | Option<[**AdStatus**](AdStatus.md)> |  |  |
**platform** | Option<**String**> | A content name filters that platform only. An ads connection name covers all its rows: metaads matches facebook and instagram. |  |
**account_id** | Option<**String**> | Account ID |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (e.g. act_123 for Meta). Mirrors the same filter on /v1/ads/campaigns and /v1/ads/tree. |  |
**page_id** | Option<**String**> | Meta only: Facebook Page ID. Returns only ads whose creative is backed by this Page (a Meta ad account serves ads for every Page in the Business Manager). Matches each ad's `creative.pageId`; ads with no page signal (rare IG-only creatives) never match. Mirrors the same filter on /v1/ads/campaigns and /v1/ads/tree. |  |
**profile_id** | Option<**String**> | Profile ID |  |
**campaign_id** | Option<**String**> | Platform campaign ID (filter ads within a campaign) |  |
**ad_set_id** | Option<**String**> | Platform ad set ID (filter ads within an ad set, the /{adset_id}/ads read of an adset-centric dashboard). |  |
**platform_ad_id** | Option<**String**> | Platform ad ID, or up to 100 comma-separated (`?platformAdId=120,121`). Returns the ads with these platform-side ad IDs. |  |
**effective_object_story_id** | Option<**String**> | Facebook `{pageId}_{postId}` of the post the ad's engagement lives on (Meta `effective_object_story_id`). Use to map a Business-Manager-visible post back to the Zernio ad. |  |
**effective_instagram_media_id** | Option<**String**> | Instagram media ID of the boosted post (Meta `effective_instagram_media_id`). Use to map a Business-Manager-visible IG post back to the Zernio ad. For a boosted reel it can differ from the media ID you boosted (`platformPostId`), so filter by the ID shown on the ad, not the original reel ID. |  |
**from_date** | Option<**String**> | Start of metrics date range (YYYY-MM-DD). Defaults to 90 days ago. |  |
**to_date** | Option<**String**> | End of metrics date range (YYYY-MM-DD). Defaults to today. Max 730-day range. |  |
**view** | Option<**String**> | `full` (default) returns every field. `summary` is about 80% smaller per ad and keeps only:  - `_id`, `name`, `platform`, `status`, `platformStatus`, `servingStatuses` (left out when empty), `configuredStatus`, `reviewStatus`, `issuesInfo` (left out when null), `rejectionReason`, `goal`. - The platform ids, `accountId`, `profileId`, `campaignName`, `adSetName`, `budget`, `currency`, `isExternal`, `creativeType`, `platformCreatedAt`, `createdAt`. - `postId` as the post id, not the expanded post. - `creative` with only `headline`, `body` (cut to 200 characters), `linkUrl`, `callToAction` and `effectiveObjectStoryId`. - `metrics` without `costPerAction` and without any metric that is 0: an absent metric means 0.  Read one ad with `platformAdId` and `view=full` for the rest. |  |[default to full]
**include_metrics** | Option<**bool**> | Set `false` to read the ads without metrics: no `metrics` field, no metrics read and no metrics backfill, so a call that only needs names and ids is cheap. |  |[default to true]

### Return type

[**models::AdsListResponse**](AdsListResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ads_alerts

> models::ListAdsAlerts200Response list_ads_alerts(account_id, profile_id, include_dismissed)
List ads that need attention

Lists what needs attention across your ads, most severe first:  - ads created in the last 90 days that were rejected - campaigns the platform reports delivery issues on - Meta ad accounts with a failed or overdue payment, or disabled while holding live ads - campaigns that spent on 3 or more of the last 7 days without a result (conversion, lead, purchase or conversation goals) - budgets spent to their daily cap yesterday - ads connections that need reconnecting while they still hold live ads - ad accounts whose sync has been failing, including Meta, Google and TikTok ones that are disabled or refuse the connected login  Built from stored data and the last 7 days of synced metrics, so it costs no platform call.  Each alert has a stable `id`. Dismiss one with `POST /v1/ads/alerts/{alertId}/dismiss` to hide it for 30 days. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | Option<**String**> | Only alerts of this ads connection (sibling-expanded like /v1/ads/tree). Omit for every ad account the API key can reach. |  |
**profile_id** | Option<**String**> | Only alerts of the ads connections on this profile. Omit for every profile the API key can reach. |  |
**include_dismissed** | Option<**bool**> | Also return dismissed alerts, with `dismissed: true`. |  |[default to false]

### Return type

[**models::ListAdsAlerts200Response**](listAdsAlerts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ads_by_performance

> models::AdsPerformanceResponse list_ads_by_performance(account_id, from_date, to_date, ad_account_id, platform, sort_by, limit)
Rank ads by performance

Returns an ads account's ads ranked by spend, impressions, clicks, results or ROAS over a date range, each with its creative (type, thumbnail, headline, body, link) and campaign.  Use it to see which creatives perform best, and from `frequency` which ones the same people keep seeing. `accountId` is sibling-expanded like `/v1/ads/timeline`.  Money is ranked by its raw amount, so pass `adAccountId` when the connection's ad accounts bill in different currencies.  A Meta range older than the imported history answers `202` with `backfillPending: true` and the covered part; repeat the request until it returns 200. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Account ID. Sibling-expanded to its linked posting and ads pair. An id the API key cannot reach answers 404. | [required] |
**from_date** | **String** | Inclusive start of the range (YYYY-MM-DD). | [required] |
**to_date** | **String** | Inclusive end of the range (YYYY-MM-DD). Max 730-day range. | [required] |
**ad_account_id** | Option<**String**> | Optional platform-native ad account ID (e.g. Meta `act_…`) to rank one ad account only. |  |
**platform** | Option<**String**> | Restrict to one platform. |  |
**sort_by** | Option<**String**> | Metric the ads are ranked by, highest first. |  |[default to spend]
**limit** | Option<**i32**> | How many ads to return. |  |[default to 50]

### Return type

[**models::AdsPerformanceResponse**](AdsPerformanceResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_bid_strategies

> models::ListBidStrategies200Response list_bid_strategies(account_id, ad_account_id, customer_id, from_date, to_date)
List portfolio bid strategies

Lists a Google Ads account's shared bid strategies with how many campaigns use each and how they performed.  The bidding strategy report covers type, status, campaign count, clicks, cost, cost per conversion, impressions, average CPC and conversions over the date range (default last 30 days).  ### Data source  It reads Google's `bidding_strategy` resource, cached for the quota window, and draws on the shared Google Ads operations budget.  The response carries `cachedAt` and `stale`, set when a quota-exhausted call falls back to the last-good copy instead of a live read. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Defaults to the account's connected customer. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |
**from_date** | Option<**String**> | Defaults to 30 days ago. |  |
**to_date** | Option<**String**> | Defaults to today. |  |

### Return type

[**models::ListBidStrategies200Response**](listBidStrategies_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_campaign_assets

> models::ListCampaignAssets200Response list_campaign_assets(campaign_id, account_id, ad_account_id, customer_id)
List campaign assets

Lists the sitelinks, callouts and other assets attached directly to a Google campaign, and its business name and logo with their approval status.  Fresh reads are cached for 10 minutes; exhausted quota may return the last successful read with stale=true. Inherited assets are not included. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Numeric Google platform id. | [required] |
**account_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |

### Return type

[**models::ListCampaignAssets200Response**](listCampaignAssets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_campaign_negative_keyword_lists

> models::ListAdNegativeKeywordLists200Response list_campaign_negative_keyword_lists(campaign_id, platform)
List campaign negative lists

Lists the shared negative keyword lists attached to a Google campaign, separate from its own campaign-level negatives.  Google Ads shared negative keyword lists (shared_set type NEGATIVE_KEYWORDS). Reads are cached for 10 minutes; quota exhaustion may return the last successful result for up to 7 days with stale=true. Customer selection is limited to this connection and its account scope. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** |  | [required] |
**platform** | Option<**String**> |  |  |

### Return type

[**models::ListAdNegativeKeywordLists200Response**](listAdNegativeKeywordLists_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_campaign_negative_keywords

> models::ListCampaignNegativeKeywords200Response list_campaign_negative_keywords(campaign_id, platform)
List campaign-level negative keywords

Lists the negative keywords set on a whole Google campaign, separate from ad group negatives.  It returns the campaign-level negative keywords (`campaign_criterion.negative`), distinct from the ad-group-level negatives under `GET /v1/ads/keywords`.  ### Caching and quota  Results are cached for the quota window (not synced to Postgres) and gated by the shared Google Ads operations budget, like every other on-demand Google surface.  The response carries `cachedAt` and `stale`, set when a quota-exhausted call falls back to the last-good copy instead of a live read.  ### Platform  The platform is always discovered from the campaign itself. A campaign on another platform than Google or Amazon returns 501 rather than 404, whether or not `platform` was passed.  ### Amazon  Amazon Sponsored Products campaigns hold campaign-level negative keywords (exact or phrase), read live with no cache (`cachedAt` null). Sponsored Brands and Sponsored Display campaigns have none and return 422. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Platform campaign ID | [required] |
**platform** | Option<**String**> | Optional and NOT authoritative: the resolved campaign's own platform decides 200 vs 501, never this hint. |  |

### Return type

[**models::ListCampaignNegativeKeywords200Response**](listCampaignNegativeKeywords_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_google_asset_groups

> models::ListGoogleAssetGroups200Response list_google_asset_groups(campaign_id)
List Performance Max asset groups

Lists a Performance Max campaign's asset groups with their linked text, image and YouTube assets.  Each asset carries Google's policy review of it in that group (`policySummary`), and each group its `primaryStatus` and `primaryStatusReasons`, so a disapproved asset or group shows here without a separate call. `GET /v1/ads/{adId}/review` reads the same verdict live for one asset group.  campaignId is the platform campaign id returned by creation or the campaign list. The campaign must be visible to the caller.  ### Caching  Uses a 10-minute cache, with the last successful response served as stale when Google quota is exhausted.  ### What is left out  - Removed groups and asset links are excluded. - Campaign-level brand assets on campaigns with brand guidelines enabled are not included. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google Ads campaign id. | [required] |

### Return type

[**models::ListGoogleAssetGroups200Response**](listGoogleAssetGroups_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_google_recommendations

> models::ListGoogleRecommendations200Response list_google_recommendations(account_id, ad_account_id, customer_id, campaign_id, types)
List Google Ads recommendations

Lists Google's optimization suggestions for an ad account, with the estimated impact of each.  ### What each recommendation includes  - type - estimated impact (base vs potential metrics, cost in account currency units) - the campaign, ad group or budget they target - the type-specific payload Google returns (`details`, in Google's own shape with micros)  Filter by campaignId and types.  Cached for 10 minutes and cleared by apply or dismiss. Served stale when Google quota is exhausted. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Google customer id, digits only. Defaults to the connection's only customer. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for consistency with other Google endpoints. |  |
**campaign_id** | Option<**String**> | Only recommendations targeting this campaign. |  |
**types** | Option<**String**> | Comma-separated Google RecommendationType values, for example CAMPAIGN_BUDGET,KEYWORD,SET_TARGET_CPA. |  |

### Return type

[**models::ListGoogleRecommendations200Response**](listGoogleRecommendations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_shared_budgets

> models::ListSharedBudgets200Response list_shared_budgets(account_id, ad_account_id)
List shared budgets

Lists a Google Ads account's shared budgets and how many campaigns draw from each.  Lists the Google Ads customer's shared campaign budgets (`campaign_budget.explicitly_shared` = true, not removed), with how many campaigns use each. Move a campaign onto one with `sharedBudgetId` on PUT /v1/ads/campaigns/{campaignId}. Google only; other platforms return 501. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Defaults to the account's connected customer. |  |

### Return type

[**models::ListSharedBudgets200Response**](listSharedBudgets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_tik_tok_smart_plus_reviews

> models::ListTikTokSmartPlusReviews200Response list_tik_tok_smart_plus_reviews(account_id, ad_account_id, include_deleted, max_age_seconds, page, page_size)
Review status of every TikTok Smart+ ad of an advertiser

Returns the review verdict of every Upgraded Smart+ ad of one TikTok advertiser, with each creative's verdict, in one paginated read.  Use it to refresh reviews periodically: one call (plus its pages) per advertiser per refresh, instead of `GET /v1/ads/{adId}/tiktok-smart-plus-review` per ad.  ### How Zernio reads TikTok  1. Zernio lists the advertiser's Smart+ ads with `/smart_plus/ad/get/` (deleted ones only with `includeDeleted=true`). 2. It reads `/smart_plus/ad/review_info/` for Smart+ ads holding up to 50 creatives in total per call (TikTok refuses more). A Smart+ ad with more than 50 creatives is read alone. 3. Calls run across ad groups, one after another while TikTok accepts them, for up to 20 seconds per request. Ads not reached are read by the next request, which can come right away.  One request per advertiser and connection refreshes at a time. A parallel request sends no review call and answers what is stored with `refreshState: paused` and `retryAfterSeconds: 20`.  A full refresh of N Smart+ ads with C creatives in total costs about `ceil(N / 100)` listing calls and `ceil(C / 50)` review calls on TikTok.  When TikTok still refuses a call for its creative count, Zernio lowers the creative cap for that advertiser and reads the same ads again in smaller calls, never resending the refused size.  ### Stale while refreshing  Every review is stored for 24 hours per connection, advertiser and Smart+ ad (shared with the single-ad read). `readAt` is always the time TikTok answered, never rewritten when served from the store.  `maxAgeSeconds` (default 3600) is the freshness window:  - A review read within it is fresh and costs no TikTok call. - An older one is still returned in `items` but is read again. - A Smart+ ad never read is also read.  Each request alternates one batch of Smart+ ads never read (live, then deleted with `includeDeleted=true`) with one batch of stale ones, oldest `readAt` first.  So a quota pause starves neither, progress carries over between requests, and an ad already read never goes back to pending. A stored review is replaced only by a successful read.  ### Response fields  - `counts`: splits the Smart+ ads on this page into `fresh`, `stale`, `pending` and `failed`. - `oldestReadAt`: the oldest `readAt` of `items`. - `incomplete`: true only while some Smart+ ad of the page has never been read (`pending > 0`). - `allFresh`: staleness is reported apart. True when every item and refusal of the page is within `maxAgeSeconds` and nothing is pending. - `refreshState`: `paused` or `refused` when Zernio could not refresh some due ads of the page because review reads are held or TikTok refused them over quota. - `retryAfterSeconds` (also in the `Retry-After` header): when that later read can reach TikTok, even with nothing pending.  A page with stale items and nothing pending is complete (`incomplete: false`). Move on, and a later read refreshes it oldest first.  On 2026-10-25 TikTok's quota allowed about 130 to 230 Smart+ ads per advertiser per hour (about 11.5 ads and 4 creatives per successful call). A larger advertiser cannot be fully refreshed within one hour, so its pages stay complete but not `allFresh`.  ### Listing freshness  The listing is stored with the time it was read (`listing.readAt`) and listed again when it is older than `maxAgeSeconds`. So it can be up to `maxAgeSeconds` old: a Smart+ ad created on TikTok appears after at most that long (one hour by default).  - `listing.source: fresh`: the listing was read within `maxAgeSeconds`. - `listing.source: fallback`: relisting failed, so Zernio serves the stored listing, with the relist error in `listing.error`, instead of failing the request.  Only when no listing was ever stored does the listing error fail the request.  ### Review quota  TikTok's review endpoint has a strict quota of its own (TikTok documents neither the quota nor its scope). One request keeps reading batches (up to 50 creatives each) while TikTok accepts them.  Zernio may hold review reads after an overage: about 60 seconds, then 120 and up to 240 while TikTok keeps refusing, and about 60 again after a successful call, each with up to 10% of random jitter.  When TikTok is over quota (or reads are held), Zernio stops calling TikTok and answers 200 with the reviews it has:  - stale reviews in `items` - the Smart+ ads never read in `pendingSmartPlusAdIds` - `incomplete: true` when any are pending - `refreshState` (`paused` or `refused`) with `retryAfterSeconds` (also in the `Retry-After` header) whenever due ads were left unread  Every Smart+ ad of the page is in `items`, `failedSmartPlusAds` or `pendingSmartPlusAdIds`. Wait `retryAfterSeconds` and read the same page again: only the stale and pending ads reach TikTok.  ### Refused ads  A Smart+ ad whose review TikTok refuses on its own (for example one deleted on TikTok since the listing was read) is returned in `failedSmartPlusAds` with TikTok's error and `refusedAt`. The rest of the page is still read.  Zernio finds it by splitting the refused batch in halves, at most 16 extra TikTok calls per page. Ads still unresolved after that keep their stored review, or stay in `pendingSmartPlusAdIds` when they have none, and are read again by the next request, in turn with the other due ads.  A refusal of a single ad is stored for 24 hours and read again once it is older than `maxAgeSeconds`. When an ad has both a stored review and a stored refusal, the more recent one is returned.  When both halves of a refused batch are refused with the same TikTok error (for example a permission error), Zernio stops calling TikTok for that page:  - If every Smart+ ad of the page has a stored review or refusal, it serves them and returns the refusal in `reviewError`. - If some ad was never read, the whole request fails with that error.  ### Paging  Items are sorted by `adGroupId`, then `smartPlusAdId`, so pages are stable.  Keep one page in flight per advertiser and read its pages one after another. Parallel pages of one advertiser spend its review quota at the same time and come back incomplete.  Production logs suggest the quota is counted per advertiser (not confirmed by TikTok), so different advertisers have been read in parallel without throttling each other. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | A tiktok or tiktokads account ID | [required] |
**ad_account_id** | **String** | TikTok advertiser ID | [required] |
**include_deleted** | Option<**bool**> | Also return Smart+ ads deleted on TikTok (listed with `primary_status: STATUS_ALL`). |  |[default to false]
**max_age_seconds** | Option<**i32**> | Freshness window in seconds. Reviews, refusals and the listing read within it are served without calling TikTok; older ones are still returned but read again, oldest first. |  |[default to 3600]
**page** | Option<**i32**> |  |  |[default to 1]
**page_size** | Option<**i32**> |  |  |[default to 500]

### Return type

[**models::ListTikTokSmartPlusReviews200Response**](listTikTokSmartPlusReviews_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_ad_group_assets

> models::RemoveCampaignAssets200Response remove_ad_group_assets(ad_set_id, account_id, asset_resource_names, ad_group_asset_resource_names, stage, ad_account_id, customer_id)
Remove ad-group assets

Detaches assets from a Google ad group without deleting them, so they stay in the account and on anything else they are attached to.  Google assets cannot be deleted. Other attachments remain. assetResourceNames is retained for compatibility. Fields go in the query string. A JSON body with the same fields is also accepted and, when sent, the query string is ignored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Numeric Google platform id. | [required] |
**account_id** | **String** | Zernio Google Ads connection id. | [required] |
**asset_resource_names** | [**Vec<String>**](String.md) | Asset resource names, retained for compatibility. Repeat the parameter or pass a comma-separated list. | [required] |
**ad_group_asset_resource_names** | [**Vec<String>**](String.md) | ad_group_asset resource names to remove, e.g. customers/1234567890/adGroupAssets/456~123~CALLOUT. Repeat the parameter or pass a comma-separated list. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |

### Return type

[**models::RemoveCampaignAssets200Response**](removeCampaignAssets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_ad_keyword

> models::RemoveAdKeyword200Response remove_ad_keyword(keyword_id, stage, idempotency_key)
Remove a Search keyword

Removes a single keyword or negative keyword from a Google Search, Amazon Ads or Apple Ads ad group.  Removes one keyword criterion (positive or negative) from its ad group (M.140).  ### Amazon  On Amazon the keyword is archived, which is Amazon's delete: it stays in reports and can never be enabled again.  ### Apple Ads  On Apple Ads the keyword, or an ad group or campaign negative, is deleted. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**keyword_id** | **String** | Zernio keyword ID (`id`), or Google's native `{adSetId}~{platformCriterionId}` (the tail of `resourceName`, e.g. 1234567890~987654321). A bare criterion id is rejected because it is only unique within its ad group. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::RemoveAdKeyword200Response**](removeAdKeyword_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_campaign_assets

> models::RemoveCampaignAssets200Response remove_campaign_assets(campaign_id, account_id, asset_resource_names, campaign_asset_resource_names, stage, ad_account_id, customer_id)
Remove campaign assets

Detaches assets from a Google campaign without deleting them, so they stay in the account and on anything else they are attached to.  Google assets cannot be deleted. Other attachments remain. assetResourceNames is retained for compatibility. Fields go in the query string. A JSON body with the same fields is also accepted and, when sent, the query string is ignored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Numeric Google platform id. | [required] |
**account_id** | **String** | Zernio Google Ads connection id. | [required] |
**asset_resource_names** | [**Vec<String>**](String.md) | Asset resource names, retained for compatibility. Repeat the parameter or pass a comma-separated list. | [required] |
**campaign_asset_resource_names** | [**Vec<String>**](String.md) | campaign_asset resource names to remove, e.g. customers/1234567890/campaignAssets/456~123~CALLOUT. Repeat the parameter or pass a comma-separated list. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |

### Return type

[**models::RemoveCampaignAssets200Response**](removeCampaignAssets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_google_asset_group

> models::RemoveGoogleAssetGroup200Response remove_google_asset_group(campaign_id, asset_group_id, stage, validate_only)
Remove a Performance Max asset group

Permanently removes an asset group from a Performance Max campaign (this cannot be undone).  Removes the asset group on Google (status REMOVED, not reversible). Pass validateOnly=true to validate without removing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** |  | [required] |
**asset_group_id** | **String** |  | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**validate_only** | Option<**bool**> |  |  |[default to false]

### Return type

[**models::RemoveGoogleAssetGroup200Response**](removeGoogleAssetGroup_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## replace_campaign_negative_keyword_lists

> models::ReplaceAdNegativeKeywordListKeywords200Response replace_campaign_negative_keyword_lists(campaign_id, replace_campaign_negative_keyword_lists_request, idempotency_key)
Replace campaign negative lists

Sets exactly which shared negative keyword lists apply to a Google campaign, or detaches them all, without changing the lists themselves.  Send listIds=[] to detach all negative keyword lists. Only campaign_shared_set links are changed; the lists and their keywords are preserved. Every list must belong to the campaign customer and have type NEGATIVE_KEYWORDS. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** |  | [required] |
**replace_campaign_negative_keyword_lists_request** | [**ReplaceCampaignNegativeKeywordListsRequest**](ReplaceCampaignNegativeKeywordListsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::ReplaceAdNegativeKeywordListKeywords200Response**](replaceAdNegativeKeywordListKeywords_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## replace_campaign_negative_keywords

> models::ReplaceCampaignNegativeKeywords200Response replace_campaign_negative_keywords(campaign_id, replace_campaign_negative_keywords_request, idempotency_key)
Replace campaign-level negative keywords

Replaces a Google campaign's full list of campaign-level negative keywords, or clears it.  Replaces the FULL set of campaign-level negative keywords (C.270). The desired list is diffed against what Google already has, and the difference is applied in `create`/`remove` mutates of up to 5,000 operations.  - Creates run first, so a failed batch leaves extra negatives rather than missing ones. - When the old and new sets together would pass Google's 10,000 cap, removes run first. - Send the same request again to finish a failed replace. - Send an empty array to clear every campaign negative.  The platform is always discovered from the campaign itself; a campaign on another platform than Google or Amazon returns 501 rather than 404, whether or not `platform` was sent.  ### Amazon  On an Amazon Sponsored Products campaign the missing negatives are created and the rest archived. A negative without `matchType` is exact; broad returns 422. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Platform campaign ID | [required] |
**replace_campaign_negative_keywords_request** | [**ReplaceCampaignNegativeKeywordsRequest**](ReplaceCampaignNegativeKeywordsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::ReplaceCampaignNegativeKeywords200Response**](replaceCampaignNegativeKeywords_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## replace_google_listing_group_filters

> models::ReplaceGoogleListingGroupFilters200Response replace_google_listing_group_filters(campaign_id, asset_group_id, replace_google_listing_group_filters_request)
Replace an asset group's listing-group tree

Replaces the product targeting tree of a Performance Max retail asset group; only works on campaigns linked to Merchant Center.  The current product (listing-group) tree is removed and the new one created in one atomic request. Read the current tree with GET on the asset group.  - Requires a campaign linked to Merchant Center. Other campaigns return 400 LISTING_SOURCE_NOT_ALLOWED from Google. - validateOnly: true validates without writing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google Ads campaign id. | [required] |
**asset_group_id** | **String** | Google asset group id. | [required] |
**replace_google_listing_group_filters_request** | [**ReplaceGoogleListingGroupFiltersRequest**](ReplaceGoogleListingGroupFiltersRequest.md) |  | [required] |

### Return type

[**models::ReplaceGoogleListingGroupFilters200Response**](replaceGoogleListingGroupFilters_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad

> models::UpdateAd200Response update_ad(ad_id, update_ad_request, idempotency_key)
Update ad

Changes an ad's status, budget, targeting or creative and applies the change on the platform.  Patch one or more fields on an ad. Status, budget, targeting, and creative changes are propagated to the platform.  ### Per-platform support  - **Meta** (Facebook + Instagram): all fields supported. - **TikTok**: status, budget, `name` (renames the ad), targeting (via `/v2/adgroup/update/`), and creative (via `/v2/ad/update/` patch-style: `headline` is ignored, `body` becomes `ad_text`). - **Google**: see the Google sections below. - **LinkedIn**: status, budget, targeting and creative (details below). - **Pinterest / X / OpenAI Ads**: status + budget only. Sending `targeting` or `creative` returns 501 with code `feature_not_available`. OpenAI Ads budget is the campaign's spend cap, daily or lifetime (see `budget.type` below). - **Reddit Ads**: status, budget, `name` (renames the ad) and targeting (details below).  ### Google  Supported: status, budget, and these targeting edits:  - KEYWORD edits via `targeting.keywords` / `targeting.negativeKeywords` - DEVICE bid adjustments via `targeting.devices` - LOCATION edits via `targeting.locations` (or the equivalent top-level `targeting.countries` / `regions` / `cities` / `zips` / `metros`) - LANGUAGE edits via `targeting.languages`  Each list you send becomes the FULL new set of its kind: criteria not in the list are removed. Devices are the exception: Google cannot remove them, so they are switched off with a bid modifier of 0 instead. A kind left out is untouched.  Any other `targeting` field returns 400: Google cannot mutate it post-create without recreating the campaign.  Creative edits are dispatched on the ad's `advertisingChannelType`. Every supported field replaces a whole set; a field you omit is preserved.  - **Search**: top-level `headlines`, `descriptions`, `finalUrls`, `path1` and `path2`. Use 3-15 headlines (1-30 characters) and 2-4 descriptions (1-90 characters). Omit an asset to remove it; omit pinnedField on an included asset to unpin it. Updates do not pad or truncate text. The legacy creative fields remain unsupported. - **Display**: top-level `headlines` (1-5, no pinnedField, display ads have no pinned positions), `descriptions` (1-5) and `finalUrls`, plus `creative.longHeadline`, `creative.businessName`, `creative.imageUrl` (the landscape marketing image) and `creative.squareImageUrl`. - **Performance Max**: top-level `assetGroup`, which swaps asset roles on the ad's asset group. The other creative fields return 422 for this channel, and `assetGroup` returns 422 on any other channel. - **Demand Gen**: top-level `demandGen` (see GoogleDemandGenUpdate): creative, channel and audience changes in one atomic Google request. The other creative fields return 422 for this channel.  For Display, each image URL is uploaded as a new Google asset and the ad is pointed at it.  Google assets are immutable, so the previous asset stays in the account's asset library. A new landscape image also updates `creative.assetResourceName` to the new asset, and each replaced image updates its own role in `creative.assets`.  For Demand Gen, `targeting` takes locations, languages, `locationTargetingType` and `devices`. Locations and languages are written to the ad's ad group, which Demand Gen requires, so they apply to every ad in that ad group. Campaigns migrated from Discovery that still target on the campaign keep being written there.  ### LinkedIn  - **Status and budget**: supported. - **Targeting**: countries or regions, excludedLocations (countries), the B2B facets, and audience segments. Applied to the LinkedIn Campaign via PARTIAL_UPDATE, and REPLACES the campaign's entire targetingCriteria, not a merge. - **Creative**: uploads new media, creates a replacement inline creative on the same campaign, and removes the old one (it is deleted, the ad's `platformAdId` and `creative.creativeId` move to the new creative, and the new creative keeps the old one's held-off state: `DRAFT` stays `DRAFT`). - **Name**: updating `name` returns 400 (LinkedIn does not support renaming an ad).  ### Reddit Ads  - `budget` goes to the ad's ad group, or to its campaign when the ad group spends a campaign budget. It keeps its daily or lifetime type (422 to switch). - `targeting` REPLACES the ad group's whole targeting (geo, communities, conversation keywords, interests, audiences, languages, gender), so it applies to every ad in the ad group. - `creative` returns 501: a Reddit ad runs a post, so create a new ad with the new creative instead.  ### Google location and language replacement  Locations, languages and devices are campaign-level criteria on Google, so these edits apply to every ad group and ad in the ad's campaign. Send the complete list you want to keep.  Zernio diffs it against the campaign's live criteria and sends the removes and the creates in ONE `googleAds:mutate`, so the campaign is never left with a half-applied set. Criteria already in the list keep their criterion ID and history. Excluded (negative) locations are left untouched.  - An empty location list returns 400. A Google campaign with no location criteria targets every country, which is never what \"remove my locations\" means, so omit the field instead. - Send either `targeting.locations` or the top-level geo fields, not both: mixing them returns 400.  ### Google radius targeting  `customLocations` is editable and is replaced the same way, but as its OWN set. Google models a place (LOCATION) and a point plus radius (PROXIMITY) as different criterion types, so the two are independent:  - Sending `customLocations` replaces every radius and leaves the cities and countries alone. - Sending places replaces those and leaves the radius alone. - Send `customLocations: []` to drop radius targeting entirely.  A circle you re-send unchanged keeps its criterion ID rather than being removed and recreated.  ### Google keyword replacement  These edits affect the ad's entire ad group, including sibling ads. Positive (`targeting.keywords`) and negative (`targeting.negativeKeywords`) sets are independent: omit a field to leave that set unchanged, or send `[]` to remove every keyword of that kind.  Zernio compares each supplied set with Google's live criteria by case-insensitive keyword text and match type. Text comparison does not trim whitespace.  A matching criterion is left untouched, retaining its criterion ID, enabled/paused status, keyword-level bid overrides, labels, and criterion-associated history/statistics. Zernio does not reset its quality score; Google continues to calculate scores and statistics normally.  A bare string or an object without `matchType` means `broad`, not the existing criterion's match type. For example, resending an existing `{ \"text\": \"plumber\", \"matchType\": \"exact\" }` preserves it; sending `\"plumber\"` instead removes that EXACT criterion and requests a BROAD one.  Changing text or match type removes criteria no longer requested and creates any missing criteria. New criteria get new IDs and do not inherit removed criteria's bid overrides, labels, or history. Historical reporting for a removed criterion is not transferred to its replacement.  ### Other keyword endpoints  - To add keywords without replacing a set, use [POST /v1/ads/keywords](https://docs.zernio.com/ad-campaigns/add-ad-keywords). - Use `PATCH /v1/ads/keywords/{keywordId}` to pause/enable one keyword. - Use `DELETE /v1/ads/keywords/{keywordId}` to remove it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** |  | [required] |
**update_ad_request** | [**UpdateAdRequest**](UpdateAdRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::UpdateAd200Response**](updateAd_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_campaign

> models::UpdateAdCampaign200Response update_ad_campaign(campaign_id, update_ad_campaign_request, idempotency_key)
Update a campaign

Changes a campaign's settings, such as its name, budget, bidding or tracking URLs.  Send at least one of `budget`, `bidStrategy`, `portfolioBidStrategyId`, `targetImpressionShare`, `manualCpc`, `networkSettings`, `trackingUrlTemplate`, `finalUrlSuffix`, `sharedBudgetId`, `name` or `platformSpecificData`. An unsupported field is always an error, never a silent drop.  | Body field | Meta | Google | Others | |---|---|---|---| | `bidStrategy` | Yes | Yes | 501 | | `bidAmount`, `roasAverageFloor` | 400 (ad-set level) | Yes | 400 | | `portfolioBidStrategyId` | 400 | Yes | 400 | | `targetImpressionShare` | 400 | Search only | 400 | | `manualCpc` | 400 | Search and Display | 400 | | `networkSettings` | 400 | Search only | 400 | | `trackingUrlTemplate`, `finalUrlSuffix` | 400 | Yes | 400 | | `sharedBudgetId` | 400 | Yes | 400 | | `budget` (CBO; ABO returns 409) | Yes | Daily only | OpenAI and Reddit: daily or lifetime; Amazon: daily, or the lifetime type a Sponsored Brands campaign was created with; Pinterest: on a campaign with campaign budget optimization (409 when its ad groups hold the budgets); The Trade Desk: lifetime, on the running flight (or the next one before the campaign starts); others 501 | | `name` | Yes | Yes | Microsoft and OpenAI: 501; others Yes | | `platformSpecificData.spendCap` | Yes | 400 | 400 | | `accountId` (empty campaigns) | Yes | - | - |  ### Meta  Meta budget edits check the live campaign budget, so an older local ABO stamp cannot block a CBO campaign. A successful edit repairs local ad budget fields. A live ABO campaign still returns 409 with the ad-set budget endpoint.  `accountId` forwards the update straight to Meta for a campaign with zero ads, which would otherwise 404. The response then carries `updated: 0`.  ### Google bidding  - `LOWEST_COST_WITHOUT_CAP` = Maximize Conversions - `COST_CAP` + `bidAmount` = Target CPA - `LOWEST_COST_WITH_MIN_ROAS` + `roasAverageFloor` = Target ROAS - `LOWEST_COST_WITH_MIN_ROAS` without `roasAverageFloor` = Maximize Conversion Value with no target ROAS (on a campaign that had one, the target is removed; 400 on Demand Gen) - `LOWEST_COST_WITH_BID_CAP` + `bidAmount` = Maximize Clicks with a CPC ceiling - `LOWEST_COST_WITH_BID_CAP` without `bidAmount` = Maximize Clicks with no CPC ceiling (on a campaign that had one, the ceiling is removed) - `portfolioBidStrategyId` attaches a portfolio strategy instead (exclusive with `bidStrategy`) - `targetImpressionShare` switches the campaign to Target impression share - `manualCpc: { maxCpc }` switches to Manual CPC: every ad group of the campaign gets `maxCpc` as its bid, in the same mutate  `targetImpressionShare` and `manualCpc` are each exclusive with every other strategy field.  Setting the standard triplet on a campaign that is currently on a PORTFOLIO strategy is rejected. Detach it in Google Ads first, since it is shared across campaigns.  ### Google network and tracking URLs  `networkSettings`, `trackingUrlTemplate` and `finalUrlSuffix` go out in one campaign update. Each field is sent written on its own leaf, so an omitted one keeps its current value. An empty string clears a URL field.  ### Google budgets  Google budget updates read the current budget before mutation. Shared budgets return 409 unless allowSharedBudgetUpdate=true is explicitly supplied, because the change affects every campaign using that budget.  A budget counts as shared when Google flags it as shared or when more than one campaign uses it (older budgets can serve several campaigns without the flag). Unknown sharing state also returns 409.  ### Google shared budgets (`sharedBudgetId`)  - `sharedBudgetId` moves the campaign onto a shared budget from GET /v1/ads/shared-budgets. It also needs `allowSharedBudgetUpdate: true` (409 otherwise), because the campaign then splits that budget with every campaign on it. `budget` cannot ride along. - `sharedBudgetId: null` moves it back onto a new budget of its own, sized by `budget` (required, daily). The new budget and the switch go out in one atomic Google mutate. - A campaign that already has its own budget returns 409 for null.  The budget a campaign leaves is not removed. The response carries the budget the campaign now uses.  ### OpenAI Ads  Campaigns carry exactly one spend cap. `budget.type` daily or lifetime replaces whichever cap the campaign had, with a minimum of 1 in the ad account's currency (422 below it).  Lifetime can switch to daily, but OpenAI never switches a daily cap back to lifetime (422).  ### Reddit Ads  - `budget` changes the amount of a campaign budget (Reddit campaign budget optimization). - A campaign whose ad groups carry the budget returns 409 or 422; use PUT /v1/ads/ad-sets/{adSetId} there. - Reddit cannot switch a published budget between daily and lifetime, so `budget.type` must match the current one (422 otherwise). - `bidStrategy` is set per ad group on Reddit (PUT /v1/ads/ad-sets/{adSetId}). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Platform campaign ID | [required] |
**update_ad_campaign_request** | [**UpdateAdCampaignRequest**](UpdateAdCampaignRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::UpdateAdCampaign200Response**](updateAdCampaign_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_campaign_status

> models::UpdateAdCampaignStatus200Response update_ad_campaign_status(campaign_id, update_ad_campaign_status_request, idempotency_key)
Pause or resume a campaign

Pauses or resumes a campaign, leaving the on/off switches of its ad sets and ads as they are.  It writes the campaign's own on/off switch and nothing else, on every platform: Meta, TikTok, Google, LinkedIn campaign group, Pinterest, X, ChatGPT (OpenAI).  The Trade Desk is the exception: its campaigns have no switch of their own and deliver through their ad groups. Pausing a Trade Desk campaign switches off every enabled ad group in it, and `status: active` answers 422: turn the ad groups you want back on with PUT /v1/ads/ad-sets/{adSetId}/status.  Its ad sets and ads keep their own switches:  - Pausing stops their delivery through the campaign. - Resuming lets each of them deliver again only if its own switch is on.  An ad set or ad you paused individually stays paused. Resume it with PUT /v1/ads/ad-sets/{adSetId}/status or PUT /v1/ads/{adId}/status. See the Status model in the Ad Campaigns tag.  ### Live read, then write  The campaign's switch is read from the platform first.  - **Already in the requested state:** nothing is written (`updated: 0`, `skipped: 1`, with the reason). - **Otherwise:** the switch is written (`updated: 1`), read back and stored. The delivery status of the ads under it (up to 20) is re-read and stored, so an immediate GET returns what the platform now reports.  When the campaign delivers in the requested state but some of its ads are stored in the other state, those ads are re-read and stored (up to 20, at most once every 10 minutes per campaign).  An example is ads switched on in the platform's own UI and still stored `paused`.  A stored switch never skips a write, and when the platform cannot be read the write always goes out.  On Meta the check reads the campaign's own `status`, so a delivery status such as `IN_PROCESS` or `WITH_ISSUES` does not force a write.  ### Retrying  Retrying the same request is safe: when the first call already switched the campaign, the live read answers `skipped: 1` and nothing is written twice. A call that timed out on your side may still have completed, so retry it instead of assuming it failed.  These errors fail the same way on every retry until something changes:  - `401` `reconnect_required`: the platform no longer accepts the connection's token (on Meta, code 190: expired, revoked, password changed or security checkpoint). Reconnect the account, then retry. - `422` `ad_account_unusable`: the ad account's status does not allow edits. Resolve it in the platform, then retry. - `400` `platform_api_error` saying the campaign was deleted or archived (Meta subcodes 1487566 and 3858863): there is nothing left to switch.  A Meta code 190 with subcode 464 means Meta considers the Facebook user unconfirmed. It answers `400` `platform_api_error` and retrying does not clear it: the user must log in to facebook.com and complete what Meta asks (usually confirming their email or phone), then retry. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Platform campaign ID | [required] |
**update_ad_campaign_status_request** | [**UpdateAdCampaignStatusRequest**](UpdateAdCampaignStatusRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::UpdateAdCampaignStatus200Response**](updateAdCampaignStatus_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_group_assets

> models::UpdateCampaignAssets200Response update_ad_group_assets(ad_set_id, update_campaign_assets_request)
Update ad-group assets

Edits a Google ad group's existing assets in place; the change applies everywhere that asset is used.  Send updates with assetResourceName and the fields to change. An asset is shared: changes affect every attachment using it. Omitted fields stay unchanged. The operation consumes the Google operations budget and invalidates affected cached lists. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Numeric Google platform id. | [required] |
**update_campaign_assets_request** | [**UpdateCampaignAssetsRequest**](UpdateCampaignAssetsRequest.md) |  | [required] |

### Return type

[**models::UpdateCampaignAssets200Response**](updateCampaignAssets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_keyword

> models::UpdateAdKeyword200Response update_ad_keyword(keyword_id, update_ad_keyword_request, idempotency_key)
Update a Search keyword

Pauses, re-enables or sets the bid of a single Google Search, Amazon Ads or Apple Ads keyword. Send `status`, `cpcBid` or both.  Changes `ad_group_criterion.status` (M.140) and `ad_group_criterion.cpc_bid_micros` for one keyword criterion.  `cpcBid` is in the ad account currency and takes effect only under Manual CPC bidding. A keyword with no bid of its own reads back `cpcBid: null` and uses its ad group bid.  Negative keywords have no status or bid on Google and cannot be paused, enabled or given a bid.  ### Amazon  Amazon keywords take `status` and `cpcBid`. Amazon negative keywords take `status` only (a `cpcBid` on one returns 422), and a Sponsored Brands negative cannot be paused (422).  ### Apple Ads  Apple keywords take `status` and `cpcBid`, their own max CPT in the ad account currency. Apple negative keywords take `status` only (a `cpcBid` on one returns 422). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**keyword_id** | **String** | Zernio keyword ID (`id`), or Google's native `{adSetId}~{platformCriterionId}` (the tail of `resourceName`, e.g. 1234567890~987654321). A bare criterion id is rejected because it is only unique within its ad group. | [required] |
**update_ad_keyword_request** | [**UpdateAdKeywordRequest**](UpdateAdKeywordRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::UpdateAdKeyword200Response**](updateAdKeyword_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_set

> models::UpdateAdSet200Response update_ad_set(ad_set_id, update_ad_set_request, idempotency_key)
Update an ad set

Changes an ad set's settings, such as its budget, bid strategy, status or delivery options. At least one updatable field is required.  Use it for:  - ABO budget updates. - Ad-set-scoped pause/resume. - Bid-strategy edits. - Meta value-rule-set attach/detach. - Meta beneficiary and payer: `dsaBeneficiary` / `dsaPayor` for the EU, `regionalRegulatedCategories` / `regionalRegulationIdentities` for the regional regimes. - Meta-only post-launch delivery settings via `platformSpecificData`.  ### Value rule sets (Meta only)  See `/v1/ads/value-rule-sets`.  - ATTACH or REPLACE: send `valueRuleSetId`. Attachment is driven by the id's presence, so `valueRulesApplied: true` is optional. Sending a different id replaces the previous association; there is no separate replace call. - DETACH: send `valueRulesApplied: false` and OMIT `valueRuleSetId`. - Sending `valueRulesApplied: false` TOGETHER with `valueRuleSetId` returns 400 `mutually_exclusive_fields`. - Eligibility: only ad sets on `LOWEST_COST_WITHOUT_CAP` or `COST_CAP`. Meta rejects the rest server-side. - Read back with `GET /v1/ads/ad-sets/{adSetId}?fields=value_rule_set_id`. Meta does not document `value_rules_applied` as a readable ad-set field, so the boolean cannot be read back.  The `mutually_exclusive_fields` error is deliberate. Meta attaches the rule set whenever `value_rule_set_id` is present, even with `value_rules_applied` false, so echoing stored state while asking to detach would silently keep the bid adjustments live.  ### Bid strategy compatibility (per Meta's spec)  - `LOWEST_COST_WITHOUT_CAP`: no `bidAmount`, no `roasAverageFloor`. - `LOWEST_COST_WITH_BID_CAP` / `COST_CAP`: `bidAmount` REQUIRED (whole currency units). - `LOWEST_COST_WITH_MIN_ROAS`: `roasAverageFloor` REQUIRED (decimal multiplier, e.g. 2.0 = 2.0x ROAS).  Meta only: send `bidAmount` WITHOUT `bidStrategy` to change the cap amount on an ad set whose strategy (its own, or the campaign's under CBO) is COST_CAP / LOWEST_COST_WITH_BID_CAP, leaving the strategy untouched.  Send `roasAverageFloor` WITHOUT `bidStrategy` the same way to change the floor of a LOWEST_COST_WITH_MIN_ROAS ad set. Either field against an incompatible current strategy is a 400.  Meta CBO (the campaign holds the budget): the campaign also holds the bid strategy, so only `bidAmount` or `roasAverageFloor` is written on the ad set. A `bidStrategy` equal to the campaign's is accepted; a different one is a 409 (change it with PUT /v1/ads/campaigns/{campaignId}).  ### Delivery settings and budget  Delivery settings are validated by Meta against the campaign objective. Incompatible combinations (e.g. a billingEvent the optimization goal doesn't allow) surface as 400s from Meta.  When updating `budget` on an ad set whose campaign holds the budget (CBO), the response is 409 with code `invalid_field_value`. Send it to PUT /v1/ads/campaigns/{campaignId} instead.  ### Status  `status` behaves exactly as PUT /v1/ads/ad-sets/{adSetId}/status describes. Only the ad set's own switch is written and its ads keep theirs. `statusUpdated` / `statusSkipped` report whether that switch was written or a live read showed it already in place.  ### Placements and targeting (Meta only)  `placements` and `targeting` take the same shapes as POST /v1/ads/create. Meta replaces an ad set's targeting wholesale, so Zernio reads the live targeting first, changes only what the request names and writes the merged spec back.  Custom audiences, geo, age, interest groups and `targeting_automation` you do not send are kept.  Locations are replaced as a set: sending any location field (countries, countryGroups, regions, cities, zips, metros, customLocations, places, neighborhoods) replaces every included location on the ad set, because Meta ORs them together. Resend the ones to keep. Meta's `location_types` and other geo settings Zernio does not model are always kept.  - `placements` replaces the whole placement set. - `placements: null` returns the ad set to automatic placements. - Omitting it leaves placements as they are.  Other platforms return 400 for either field before anything in the request is written (use PUT /v1/ads/{adId} with `targeting` where that platform supports it).  `rawTargeting` (Meta only) takes Meta's own snake_case keys, as on create, for what `targeting` cannot express: one `flexible_spec` group ORing several kinds, `exclusions`, and similar.  - Each raw key replaces the live key of the same name; `null` removes it. Keys you don't send are kept. - A raw `geo_locations` that sends any location list replaces every live location list, as above. - `targeting` and `placements` in the same request are applied on top and win on the same key. - Raw `flexible_spec` with a structured detailed-targeting field (interests, behaviors, work fields, incomeTier), or raw `excluded_geo_locations` with `excludedLocations`, returns 400: send that targeting in one of them. - Other networks, an empty object and the retired `video_feeds` Facebook position return 400.  The live read and the `incomeTier` lookup run before any other field is written, so a 502 or 422 from them leaves the ad set unchanged.  ### Reddit Ads: budget, name and bidding  - `budget` changes the ad group's amount. An ad group that spends its campaign budget returns 422 (update the campaign instead). - Reddit cannot switch a published budget between daily and lifetime, so `budget.type` must match the current one (422 otherwise). - `name` renames the ad group.  `bidStrategy` maps to the ad group's `bid_strategy`:  - LOWEST_COST_WITHOUT_CAP: automatic bidding (BIDLESS). - LOWEST_COST_WITH_BID_CAP: MANUAL_BIDDING with `bidAmount` as the bid. - COST_CAP: MAXIMIZE_VOLUME with `bidAmount` as the cap. - LOWEST_COST_WITH_MIN_ROAS: returns 422.  ### Reddit Ads: targeting and schedule  `targeting` (same shape as on create; `placements` is a 400) and `startDate` / `endDate` change the ad group with one PATCH to Reddit. Read the current values with GET /v1/ads/ad-sets/{adSetId}/targeting.  Zernio reads the live ad group first and replaces only the targeting groups the request names:  - The included locations (`countries`, `regions`, `metros`, `cities`, `zips`) are one list on Reddit, so sending any of them replaces all included locations. - Devices, platforms, carriers and automated expansion set in Reddit Ads Manager are kept.  The schedule is checked against the campaign before anything in the request is written. Each of these returns 400 naming `startDate` or `endDate`:  - The ad group starts before a campaign that starts in the future. - The ad group ends after the campaign's end. - Under campaign budget optimization, it must end by the campaign end (and has no end date when the campaign has none).  Zernio never resends the PATCH on its own, so after a 5xx read the ad group back before retrying. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Platform ad set ID | [required] |
**update_ad_set_request** | [**UpdateAdSetRequest**](UpdateAdSetRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::UpdateAdSet200Response**](updateAdSet_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_set_status

> models::UpdateAdSetStatus200Response update_ad_set_status(ad_set_id, update_ad_set_status_request, idempotency_key)
Pause or resume a single ad set

Pauses or resumes one ad set without touching its campaign, its sibling ad sets or the switches of its ads.  It is a thin wrapper over PUT /v1/ads/ad-sets/{adSetId} for callers that only want the status toggle and prefer a symmetric URL to /v1/ads/campaigns/{campaignId}/status.  ### What is written  It writes the ad set's own on/off switch and nothing else, on every platform:  - Meta: `configured_status` - TikTok: ad group `operation_status` - Google: ad group status - LinkedIn: campaign - Pinterest: ad group - X: line item - ChatGPT (OpenAI): ad group - Reddit: ad group `configured_status`  Its ads keep their own switches: an ad you paused individually stays paused when the ad set resumes.  The campaign above is not touched either, so an ad set resumed under a paused campaign reads `status: paused` until the campaign is resumed too. See the Status model in the Ad Campaigns tag.  ### Live read, then write  The ad set's switch is read from the platform first.  - When that live read shows it already in the requested state, nothing is written (`updated: 0`, `skipped: 1`, with the reason). - In that case, when the ad set delivers in that state but some of its ads are stored in the other state, those ads (up to 20, at most once every 10 minutes per ad set) are re-read and stored. - Otherwise the switch is written (`updated: 1`), read back and stored. The delivery status of its ads (up to 20) is re-read and stored, so an immediate GET returns what the platform now reports.  A stored switch never skips a write, and when the platform cannot be read the write always goes out.  On Meta the check reads the ad set's own switch (`status`). So a repeated request skips even while `platformAdSetStatus` reads `CAMPAIGN_PAUSED`, `WITH_ISSUES` or `IN_PROCESS`. On Reddit `platformAdSetStatus` is the ad group's own switch (`configured_status`), so a skipped request returns it as already in the requested state. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_set_id** | **String** | Platform ad set ID | [required] |
**update_ad_set_status_request** | [**UpdateAdSetStatusRequest**](UpdateAdSetStatusRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::UpdateAdSetStatus200Response**](updateAdSetStatus_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_status

> models::UpdateAdStatus200Response update_ad_status(ad_id, update_ad_status_request, idempotency_key)
Pause or resume a single ad

Pauses or resumes a single ad without touching its ad set, campaign or sibling ads.  ### What it flips  Ad-scoped pause/resume flips ONLY this ad's own switch, never its parent ad set or campaign, so sibling ads keep running:  - Meta `configured_status` - TikTok `operation_status` - Google ad group ad status - LinkedIn creative - Pinterest ad - Reddit ad `configured_status`  X is the exception: its smallest switch is the line item.  It is a thin wrapper over the `status` field of PUT /v1/ads/{adId}, for callers that want a URL symmetric to /v1/ads/campaigns/{campaignId}/status and /v1/ads/ad-sets/{adSetId}/status.  ### Own switch vs delivery status  The ad's own switch is independent of its delivery status.  - An ad paused only because its campaign or ad set is off (`status: paused`, `configuredStatus: ACTIVE`) can still be switched off here. - Switching an ad on under a paused campaign leaves it `paused` until the campaign is resumed.  After the write the switch is read back from the platform and returned as `configuredStatus`, together with the resulting delivery `status`.  ### Identifiers  `{adId}` accepts the same identifier dialects as GET/PUT /v1/ads/{adId}: Zernio hex `_id`, Meta numeric `platformAdId`, or the creative's effective story/media IDs.  `platform` is inferred from the ad, so it's not required in the body.  ### Skips  These requests are skipped:  - Ads in terminal statuses (rejected, completed, cancelled). - A request whose target already matches the ad's own switch as read LIVE from the platform. A stored value is never trusted alone, since the switch may have been changed in the platform's own UI.  A skip also returns that live read. The rolled-up `status` never decides a skip. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Zernio `_id` (hex), Meta `platformAdId` (numeric), or one of the creative's effective story/media IDs. | [required] |
**update_ad_status_request** | [**UpdateAdStatusRequest**](UpdateAdStatusRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::UpdateAdStatus200Response**](updateAdStatus_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_bid_strategy

> models::UpdateBidStrategy200Response update_bid_strategy(strategy_id, update_bid_strategy_request)
Update portfolio bid strategy

Renames a shared Google Ads bid strategy or changes its target CPA or ROAS.  The strategy's status is output only on Google's side, so it cannot be changed here; remove a strategy in Google Ads.  ### When to send `type`  `type` is only needed alongside `targetCpa`/`targetRoas`, to disambiguate the field Google writes to:  - TARGET_CPA and MAXIMIZE_CONVERSIONS both take a target CPA. - TARGET_ROAS and MAXIMIZE_CONVERSION_VALUE both take a target ROAS.  The strategy's family is otherwise immutable once created. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**strategy_id** | **String** | Numeric Google Ads bid strategy id. | [required] |
**update_bid_strategy_request** | [**UpdateBidStrategyRequest**](UpdateBidStrategyRequest.md) |  | [required] |

### Return type

[**models::UpdateBidStrategy200Response**](updateBidStrategy_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_campaign_ad_schedule

> models::UpdateCampaignAdSchedule200Response update_campaign_ad_schedule(campaign_id, update_campaign_ad_schedule_request)
Replace a campaign's ad schedule (dayparting)

Replaces the days and hours a Google campaign runs, or clears them so it serves around the clock.  This is a REPLACE, not a merge: windows you leave out stop serving. Send `schedule: []` to clear dayparting, which returns the campaign to serving around the clock.  ### Rules  Google rules are enforced here, so you get a named field instead of a criterion error:  - at most 6 windows per day - a window must end after it starts - windows on the same day may not overlap - `endHour` 24 is midnight and cannot carry minutes - minutes are quarter-hours only (0, 15, 30, 45) - `bidModifier` is 0.1-10.0. Google's 0 means \"off\" for devices only, so a window is switched off by leaving it out.  Windows are half-open (Google is exclusive of the end minute), so 09:00-12:00 and 12:00-17:00 on the same day are adjacent and both valid.  ### How it is applied  Google cannot edit an ad schedule in place (every AdScheduleInfo field is prohibited on update). So this removes the live criteria and creates the new ones in a single atomic mutate.  The response is read back from Google and carries the new criterion ids. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Numeric Google platform campaign id. | [required] |
**update_campaign_ad_schedule_request** | [**UpdateCampaignAdScheduleRequest**](UpdateCampaignAdScheduleRequest.md) |  | [required] |

### Return type

[**models::UpdateCampaignAdSchedule200Response**](updateCampaignAdSchedule_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_campaign_assets

> models::UpdateCampaignAssets200Response update_campaign_assets(campaign_id, update_campaign_assets_request)
Update campaign assets

Edits a Google campaign's existing assets, such as sitelinks or callouts, in place; the change applies everywhere that asset is used.  Send updates with assetResourceName and the fields to change. An asset is shared: changes affect every attachment using it. Omitted fields stay unchanged. The operation consumes the Google operations budget and invalidates affected cached lists. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Numeric Google platform id. | [required] |
**update_campaign_assets_request** | [**UpdateCampaignAssetsRequest**](UpdateCampaignAssetsRequest.md) |  | [required] |

### Return type

[**models::UpdateCampaignAssets200Response**](updateCampaignAssets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_campaign_conversion_goals

> models::UpdateCampaignConversionGoals200Response update_campaign_conversion_goals(campaign_id, update_campaign_conversion_goals_request)
Update campaign conversion goals

Changes which conversions a Google campaign bids on, switching between account-default goals, its own goals or a custom goal.  In one mutate, it can:  - set `biddable` on campaign goals - switch `goalConfigLevel` - point the campaign at a custom conversion goal  `customConversionGoalId: null` clears it. Google refuses that (400) while the campaign stays at CAMPAIGN level with no biddable goals, so send `goalConfigLevel: CUSTOMER` with it to fall back to the account goals.  Google reports a goal `category` or `origin` newer than the Google Ads API version Zernio uses as `UNKNOWN`. Such a goal cannot be changed through the API.  Sending it in `goals` (or sending `UNSPECIFIED`) is a 400 naming that goal, before Google is called. Leave it out and change it in Google Ads.  Returns the re-read campaign goals. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google campaign id | [required] |
**update_campaign_conversion_goals_request** | [**UpdateCampaignConversionGoalsRequest**](UpdateCampaignConversionGoalsRequest.md) |  | [required] |

### Return type

[**models::UpdateCampaignConversionGoals200Response**](updateCampaignConversionGoals_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_campaign_targeting

> models::UpdateCampaignTargeting200Response update_campaign_targeting(campaign_id, update_campaign_targeting_request)
Edit a Google campaign's device, location, excluded location, language, user list, or audience mode targeting

Changes a Google campaign's device, location, excluded location, language or user list targeting, or its audience mode, after it was created. Google only; every other platform returns 501.  Google Ads compliance row M.10: geo and language targeting set at creation must stay editable afterwards.  Send at least one of `devices`, `locations`, `excludedLocations`, `languages`, `locationTargetingType`, `audienceInclude`, `audienceExclude`, `audienceMode`. Each provided field REPLACES that field's existing criteria on the campaign (a full set, not a delta). Fields left out of the body are untouched.  ### Fields  - `devices`: the full set of device bid modifiers. A supported device you leave out is switched off with a bid modifier of 0, since Google cannot remove a device criterion. A device the campaign's channel does not carry, and a set that switches every device off, both return 422. - `locations`: see below. - `excludedLocations`: see below. - `languages`: an array of Google's language codes (ISO 639-1, plus variants such as `zh_CN`). An unknown code returns 400. - `audienceInclude` / `audienceExclude` / `audienceMode`: see below. - `locationTargetingType`: switches who the location targeting reaches. `presence` (people in or regularly in the locations) or `presence_or_interest` (also people searching for or interested in them). Example: `{ \"platform\": \"google\", \"targeting\": { \"locationTargetingType\": \"presence\" } }`.  ### Locations  `locations` accepts the same shapes as campaign creation: a bare array of ISO country codes, or an object with `countries`/`regions`/`cities`/`zips`/`metros` key lists (`key` from GET /v1/ads/targeting/search?dimension=geo).  Excluded locations are left untouched by `locations`. An empty location list returns 400 instead of removing every criterion: a Google campaign with no location criteria targets every country, so omit `locations` to leave targeting alone.  ### Excluded locations  `excludedLocations` takes the same two shapes and replaces the campaign's negative location criteria (the places it never serves in), leaving the targeted `locations` untouched.  - An empty list (or `{}`) removes every exclusion. - Radius exclusions are not supported. - A place cannot be both targeted and excluded: a request whose result would leave one on both sides returns 400 before anything is written. - Moving a place from one side to the other in the same request is applied atomically.  Example: `{ \"platform\": \"google\", \"targeting\": { \"excludedLocations\": { \"countries\": [\"CA\"], \"regions\": [\"21137\"] } } }`.  ### User lists  `audienceInclude` and `audienceExclude` take numeric Google Ads user list ids (GET /v1/ads/audiences). Each replaces the campaign's included or excluded user lists (audience segments).  - `[]` or `null` clears that side; a side left out is untouched. - A list cannot be both included and excluded: 400 before anything is written. Moving one between the sides in the same request is atomic. - Whether an included list only adjusts bids or restricts who sees the ads depends on the campaign's audience mode, below. - Not available on Performance Max (asset group signals), Demand Gen or Display. Display takes user lists on the ad group: send them with `targeting` when creating it (`POST /v1/ads/create`, also with `existingCampaignId`). - GET returns the current sets as `audienceInclude` / `audienceExclude`, so a client can add one list to what is there.  Example: `{ \"platform\": \"google\", \"targeting\": { \"audienceExclude\": [\"9353377531\"] } }`.  ### Audience mode  `audienceMode` sets how every included list on the campaign acts:  - `observation` (Google's \"bid only\"): the lists only adjust bids, and the campaign keeps its reach. The usual way to add lists. - `targeting`: the campaign shows only to people on its lists.  Rules:  - The mode is written before the lists, so a newly included list never narrows the campaign, not even for a moment. - `audienceInclude` with lists and no `audienceMode`: the campaign keeps its mode, and gets `observation` when it has none. A staged change stores that resolved mode, so its diff shows it. - Other targeting dimensions of the campaign's audience setting are kept as they are. - Not available on Performance Max, Demand Gen, App, Smart, Local, Local Services, Hotel and Travel campaigns, which have no audience setting: 400 on `targeting.audienceMode` before anything is written. - Google does not let the mode change on a campaign with Customer Match lists: 400 on `targeting.audienceMode`.  Example: `{ \"platform\": \"google\", \"targeting\": { \"audienceInclude\": [\"9353377651\"], \"audienceMode\": \"observation\" } }`.  ### Atomic writes and response  Within one field, the removes and the creates go out in ONE Google `googleAds:mutate`, so a failed edit leaves that field's previous set intact rather than a half-applied one. Each field is its own call: when one fails after others were written, the error says which were already applied.  The response includes the refreshed `devices`/`locations`/`excludedLocations`/`languages`/`audienceInclude`/`audienceExclude`/`audienceMode` state read back from Google after the edit. It also invalidates the cached copy `GET` on this campaign would otherwise keep serving.  ### Demand Gen  Google keeps a Demand Gen campaign's locations and languages on its ad groups and refuses them on the campaign.  - With one ad group, they are written there and the response carries its `adGroupId` (the campaign-level `locations`/`languages` read back then stay empty). - With several ad groups, the call returns 400 naming them. Edit each one with PUT /v1/ads/{adId} `targeting` on an ad of that ad group. - Campaigns migrated from Discovery that still target on the campaign keep being written there. - `devices` and `locationTargetingType` stay campaign-level. - `excludedLocations` is not available on Demand Gen yet and returns 400.  ### Staging  Send `stage: true` to store the edit as an ad change of type `campaign_targeting` instead of applying it. The answer is `202` with the change.  Its diff has one entry per value under `targeting`. `before` comes from the campaign's devices, locations, excluded locations, languages, location targeting type, user lists and audience mode, read live from Google.  Confirm reads them again and answers `409` if any of them changed.  A Demand Gen campaign's targeting cannot be staged yet: its locations and languages live on its ad groups, which that read does not cover. `stage: true` on one returns `400` with code `staging_not_supported` before anything is stored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google platform campaign ID | [required] |
**update_campaign_targeting_request** | [**UpdateCampaignTargetingRequest**](UpdateCampaignTargetingRequest.md) |  | [required] |

### Return type

[**models::UpdateCampaignTargeting200Response**](updateCampaignTargeting_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_google_asset_group

> models::UpdateGoogleAssetGroup200Response update_google_asset_group(campaign_id, asset_group_id, update_google_asset_group_request)
Update a Performance Max asset group

Changes a Performance Max asset group's name, status, final URLs or display paths.  Change the name, status (ENABLED or PAUSED), final URLs or display paths. Only the fields sent are written; null on path1 or path2 clears it. Change assets with the /assets endpoint and product targeting with /listing-group-filters. validateOnly: true validates without writing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Google Ads campaign id. | [required] |
**asset_group_id** | **String** | Google asset group id. | [required] |
**update_google_asset_group_request** | [**UpdateGoogleAssetGroupRequest**](UpdateGoogleAssetGroupRequest.md) |  | [required] |

### Return type

[**models::UpdateGoogleAssetGroup200Response**](updateGoogleAssetGroup_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

