# \AdLibraryApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**search_ad_library**](AdLibraryApi.md#search_ad_library) | **GET** /v1/ads/library | Search the public Ad Library



## search_ad_library

> models::SearchAdLibrary200Response search_ad_library(platform, account_id, q, page_ids, advertiser, countries, ad_type, status, platforms, media_type, languages, since, until, search_type, fields, include_media, limit, after)
Search the public Ad Library

Searches Meta's or LinkedIn's public Ad Library to see what ads other advertisers run, for competitor and market research.  ### Which library is searched  - Meta's Ad Library (`GET /ads_archive`) is searched with Zernio's own developer access, so `platform=meta` needs no connected account at all. - LinkedIn's Ad Library (`GET /rest/adLibrary`) runs on a connected `linkedin` / `linkedinads` account, passed as `accountId`. - Passing a Meta account as `accountId` also selects Meta.  Rows are returned in the platform's raw shape under `data`. `paging.after` is an opaque cursor on both (`null` when exhausted).  **Meta coverage.** Political and social-issue ads are searchable worldwide. Every other ad is in the archive only if it was delivered to the EU or UK within the last year, so a US-only commercial advertiser is invisible.  Spend, impressions and demographics are political-only fields and are left out of the default projection; request them via `fields`.  **Meta rate limit.** Meta searches are capped at 40 requests per hour per team, because all customers share Zernio's Meta quota. Meta can also throttle that shared quota. Either way you get a `429` with `Retry-After`: wait that long before retrying.  **LinkedIn coverage.** Ads served after June 1 2023, worldwide, kept for a year after their last impression. EU-delivered ads carry impression ranges and the disclosed targeting facets.  LinkedIn pages are capped at 25 ads (`limit` > 25 is a 400), and `after` is the next offset. Meta takes up to 100, or 25 with `includeMedia`.  ### Which params apply  - Both: `q`, `countries`, `limit`, `after` - Meta-only: `pageIds`, `adType`, `status`, `platforms`, `mediaType`, `languages`, `searchType`, `fields`, `includeMedia`, `since`, `until` - LinkedIn-only: `advertiser`  Passing a param the account's platform does not support is a 400 naming the param. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | Option<**String**> | Which archive to search. `meta` needs no accountId. Required unless accountId is given. |  |
**account_id** | Option<**String**> | Zernio SocialAccount id. Required for LinkedIn (linkedin / linkedinads: its token searches). Optional for Meta, where any facebook / instagram / metaads account only selects the platform. |  |
**q** | Option<**String**> | Keyword search. Meta does not translate it, so write it in the ads' language. Required unless pageIds (Meta) or advertiser (LinkedIn) is given. |  |
**page_ids** | Option<**String**> | Meta only. Comma-separated Facebook Page ids (max 10) whose ads to list. |  |
**advertiser** | Option<**String**> | LinkedIn only. Advertiser (Page) name to search. |  |
**countries** | Option<**String**> | Comma-separated ISO 3166-1 alpha-2 codes the ads reached. Meta defaults to ALL (an explicit ALL is Meta-only); LinkedIn searches every market when omitted. |  |
**ad_type** | Option<**String**> | Meta only. |  |[default to ALL]
**status** | Option<**String**> | Meta only. ACTIVE = eligible for delivery right now. |  |[default to ACTIVE]
**platforms** | Option<**String**> | Meta only. Comma-separated publisher platforms: FACEBOOK, INSTAGRAM, AUDIENCE_NETWORK, MESSENGER, WHATSAPP, OCULUS, THREADS, STREAMING_SERVICES. |  |
**media_type** | Option<**String**> | Meta only. |  |
**languages** | Option<**String**> | Meta only. Comma-separated ISO 639-1 codes of the ad text. |  |
**since** | Option<**String**> | Meta only. Earliest delivery date (YYYY-MM-DD). LinkedIn's archive does not filter by date, so it is a 400 there: filter on details.adStatistics.firstImpressionAt / latestImpressionAt instead (EU-delivered ads only). |  |
**until** | Option<**String**> | Meta only. Latest delivery date (YYYY-MM-DD); a 400 on LinkedIn, see since. |  |
**search_type** | Option<**String**> | Meta only. Whether q matches words in any order or as an exact phrase (comma-separate phrases to match all of them). It applies only with q: a search by pageIds alone ignores it. |  |[default to KEYWORD_UNORDERED]
**fields** | Option<**String**> | Meta only. Comma-separated Graph field override. Supports nested {} projections and Graph field modifiers, so a nested edge can be paged explicitly: without a .limit() modifier the expansion runs at the Meta default page size and the tail is dropped silently. |  |
**include_media** | Option<**bool**> | Meta only. When `true`, each row also carries `media`: the ad's rendered creative (images, videos, carousel cards) as direct file URLs, so you don't have to open `ad_snapshot_url` yourself.  It also carries `destination_urls`: where the ad sends people (landing page, WhatsApp, app store), unwrapped from Facebook's redirect, in the order the ad shows them. Meta's archive does not return these itself.  - Meta CDN links are signed and expire: download what you need before each item's `expires_at`. - `media` and `destination_urls` are `null` when Meta would not render the snapshot for that ad. `media` is `[]` for a text-only ad, `destination_urls` is `[]` for an ad with no outbound link (lead forms, messages). - Every ad is rendered in a browser, so responses take several seconds longer, and `limit` is capped at 25 (`limit` > 25 is a 400). - With a `fields` override that leaves out `ad_snapshot_url`, rows carry it anyway: the media is rendered from it.  |  |[default to false]
**limit** | Option<**i32**> | Rows per page, up to 100 on Meta. LinkedIn and `includeMedia=true` accept at most 25 (400 above that). |  |[default to 25]
**after** | Option<**String**> | paging.after of the previous page. |  |

### Return type

[**models::SearchAdLibrary200Response**](searchAdLibrary_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

