# \AdInsightsApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_ad_insights_report**](AdInsightsApi.md#create_ad_insights_report) | **POST** /v1/ads/insights/reports | Submit async insights report
[**generate_keyword_historical_metrics**](AdInsightsApi.md#generate_keyword_historical_metrics) | **POST** /v1/ads/keywords/historical-metrics | Get historical keyword metrics
[**generate_keyword_ideas**](AdInsightsApi.md#generate_keyword_ideas) | **POST** /v1/ads/keywords/ideas | Generate keyword ideas
[**get_ad_analytics**](AdInsightsApi.md#get_ad_analytics) | **GET** /v1/ads/{adId}/analytics | Get ad analytics
[**get_ad_insights_report**](AdInsightsApi.md#get_ad_insights_report) | **GET** /v1/ads/insights/reports/{reportRunId} | Poll an async insights report run
[**get_ads_search_terms**](AdInsightsApi.md#get_ads_search_terms) | **GET** /v1/ads/search-terms | Search terms report
[**get_campaign_analytics**](AdInsightsApi.md#get_campaign_analytics) | **GET** /v1/ads/campaigns/{campaignId}/analytics | Get campaign analytics
[**get_tik_tok_smart_plus_material_report**](AdInsightsApi.md#get_tik_tok_smart_plus_material_report) | **GET** /v1/ads/tiktok-smart-plus-materials | Per-creative performance inside TikTok Smart+ ads
[**list_local_services_lead_conversations**](AdInsightsApi.md#list_local_services_lead_conversations) | **GET** /v1/ads/local-services/leads/{leadId}/conversations | List lead conversations
[**list_local_services_leads**](AdInsightsApi.md#list_local_services_leads) | **GET** /v1/ads/local-services/leads | Google Local Services Ads leads
[**query_ad_insights**](AdInsightsApi.md#query_ad_insights) | **GET** /v1/ads/insights | Flexible live insights query



## create_ad_insights_report

> models::CreateAdInsightsReport202Response create_ad_insights_report(create_ad_insights_report_request)
Submit async insights report

Starts a background Meta insights report for long date ranges or large accounts where a live query would be too slow.  Same query surface as GET /v1/ads/insights, but in the JSON body; Meta processes the report server-side, which is the right choice for long ranges or large accounts where the sync query is slow or rate-limited. Returns a `reportRunId` to poll via GET /v1/ads/insights/reports/{reportRunId}. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_insights_report_request** | [**CreateAdInsightsReportRequest**](CreateAdInsightsReportRequest.md) |  | [required] |

### Return type

[**models::CreateAdInsightsReport202Response**](createAdInsightsReport_202_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## generate_keyword_historical_metrics

> models::GenerateKeywordHistoricalMetrics200Response generate_keyword_historical_metrics(generate_keyword_historical_metrics_request)
Get historical keyword metrics

Gets historical search volume, competition and bid ranges for up to 1,000 keywords from Google Keyword Planner.  Google Ads only. Runs Keyword Planner's generateKeywordHistoricalMetrics for up to 1,000 exact keywords: historical search volume, competition and top-of-page bid ranges, plus averageCpcMicros when includeAverageCpc is set. Rows come back verbatim; counters are int64s encoded as strings, bid/CPC values are micros of the account currency. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**generate_keyword_historical_metrics_request** | [**GenerateKeywordHistoricalMetricsRequest**](GenerateKeywordHistoricalMetricsRequest.md) |  | [required] |

### Return type

[**models::GenerateKeywordHistoricalMetrics200Response**](generateKeywordHistoricalMetrics_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## generate_keyword_ideas

> models::GenerateKeywordIdeas200Response generate_keyword_ideas(generate_keyword_ideas_request)
Generate keyword ideas

Suggests new keywords from seed keywords or a website using Google Keyword Planner, with search volume, competition and bid estimates.  Google Ads only. Runs Keyword Planner's generateKeywordIdeas from seed keywords, a seed URL, or both, returning idea rows verbatim (avgMonthlySearches, competition, competitionIndex, top-of-page bid micros, monthlySearchVolumes). Counters are int64s encoded as strings; bid values are micros of the account currency. Omitting `countries` targets worldwide. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**generate_keyword_ideas_request** | [**GenerateKeywordIdeasRequest**](GenerateKeywordIdeasRequest.md) |  | [required] |

### Return type

[**models::GenerateKeywordIdeas200Response**](generateKeywordIdeas_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_analytics

> models::AdAnalyticsResponse get_ad_analytics(ad_id, from_date, to_date, breakdowns)
Get ad analytics

Returns one ad's performance summary and daily timeline, with optional audience breakdowns on Meta, TikTok and LinkedIn.  It includes summary metrics, a daily timeline over the requested date range, and optional demographic breakdowns (Meta, TikTok and LinkedIn only). If no date range is provided, defaults to the last 90 days. Date range is capped at 730 days max.  ### History  When an ad account connects, Zernio imports its last 90 days of metrics.  - `summary` and `daily` come from those synced metrics, so they hold no data for days before that. - Breakdowns are read live from the platform over the requested range, so they are not limited by the import.  When the ad belongs to an ad account on Meta, Google, Microsoft, Pinterest, LinkedIn, Snapchat, Reddit, X, TikTok or OpenAI, a range reaching further back answers `202` with `backfillPending: true` and the covered part, while the older days are imported in the background. Repeat the request until it returns 200.  How far back: 730 days on Meta, Google, Microsoft, Pinterest, LinkedIn and Snapchat, 400 on Reddit and X, 365 on TikTok and 360 on OpenAI. Other platforms never return `202`.  The newer way to read this is `GET /v1/metrics/ads`, which reads up to 100 ads in one request, or one ad day by day with `granularity=day`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | The Zernio ad id (`_id` in `GET /v1/ads`). A platform's own ad id is refused: `GET /v1/ads?platformAdId=...` returns the ad with its `_id`. | [required] |
**from_date** | Option<**String**> | Start of date range (YYYY-MM-DD). Defaults to 90 days ago. |  |
**to_date** | Option<**String**> | End of date range (YYYY-MM-DD). Defaults to today. Max 730-day range. |  |
**breakdowns** | Option<**String**> | Comma-separated breakdown dimensions.  - **Meta**: age, gender, country, publisher_platform, device_platform, region, platform_position, impression_device, video_asset, image_asset, body_asset, title_asset. - **TikTok**: gender, age, country (or country_code), publisher_platform (or platform), ac, language, placement. TikTok serves at most 365 days per breakdown, so a longer range is read over its last 365 days and `analytics.breakdownsRange` says which window. - **LinkedIn** (firmographics): job_title, job_function, seniority, industry, company, company_size, country, region. Rows carry the raw pivot `value` plus a resolved `name`. Data is aggregated over the whole range, delayed 12-24h, and omits segments with fewer than 3 events.  **Errors:**  - A known dimension the platform cannot break down by is listed in `analytics.unsupportedBreakdowns` instead of being dropped (with guidance in `analytics.breakdownHints` where there is an alternative); the rest of the response is unchanged. - An unknown name returns 400. - A TikTok dimension that fails is listed in `analytics.breakdownErrors` and the response stays 200. - Metrics TikTok refuses for a dimension are listed in `analytics.breakdownDroppedMetrics`, and the row values derived from them are null.  |  |

### Return type

[**models::AdAnalyticsResponse**](AdAnalyticsResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_insights_report

> models::GetAdInsightsReport200Response get_ad_insights_report(report_run_id, account_id, limit, after)
Poll an async insights report run

Checks progress of a background Meta insights report and returns its results once it has finished.  Status and results for a report run created via POST /v1/ads/insights/reports. While the job runs, returns `status` and `percentCompletion`. Once `status` is \"Job Completed\" the response also carries a `data` page, cursor-paginated via `limit` / `after`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**report_run_id** | **String** |  | [required] |
**account_id** | **String** | Zernio SocialAccount id used to resolve the Meta token (must be the same connection that created the run). | [required] |
**limit** | Option<**i32**> |  |  |[default to 25]
**after** | Option<**String**> |  |  |

### Return type

[**models::GetAdInsightsReport200Response**](getAdInsightsReport_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ads_search_terms

> models::GetAdsSearchTerms200Response get_ads_search_terms(account_id, ad_account_id, customer_id, from_date, to_date, campaign_id, ad_set_id, ad_group_id, page_token)
Search terms report

Shows the actual searches that triggered your Google Ads or Apple Ads ads, with spend and results, so you can spot wasted spend and add negative keywords.  Each row is a search query with its matched-keyword status and spend metrics: the raw material for wasted-spend analysis and negative-keyword lists.  Both networks default to the last 30 days.  ### Google Ads  - Reads Google's `search_term_view`, cached for the quota window. - Rows are ordered by cost, descending. - Draws on the shared Google Ads operations budget.  The response carries `cachedAt` and `stale`, set when a quota-exhausted call falls back to the last-good copy instead of a live read.  ### Apple Ads  On an Apple Ads connection the rows are App Store searches from Apple's search term report, read live per campaign and returned in one page: `cachedAt` is null, `stale` false and `paging.nextPageToken` null. `adAccountId` is required.  - `status` is `ADDED` when the keyword that matched the search is the term itself, otherwise `NONE`. - `matchSource` is `TARGETED` (a keyword) or `AUTO` (Search Match). - `clicks` are taps and `conversions` installs. - Apple groups searches too rare to show into a row with no `searchTerm`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google Ads or Apple Ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Platform ad account ID: the Google customer ID (digits only), which defaults to the account's connected customer, or the Apple Ads ad account ID, required on Apple Ads. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |
**from_date** | Option<**String**> | Defaults to 30 days ago. |  |
**to_date** | Option<**String**> | Defaults to today. |  |
**campaign_id** | Option<**String**> | Numeric campaign id filter. |  |
**ad_set_id** | Option<**String**> | Platform ad set ID (the ad group). Same value as adSetId on listAdKeywords and /ad-sets/{adSetId}/assets. |  |
**ad_group_id** | Option<**String**> | Alias of adSetId, kept for existing callers. |  |
**page_token** | Option<**String**> | Cursor from paging.nextPageToken of the previous page. |  |

### Return type

[**models::GetAdsSearchTerms200Response**](getAdsSearchTerms_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_campaign_analytics

> models::CampaignAnalyticsResponse get_campaign_analytics(campaign_id, platform, from_date, to_date, breakdowns)
Get campaign analytics

Returns a campaign's performance summary and daily timeline, with optional breakdowns by age, gender and other audience dimensions.  One call returns analytics for a whole campaign:  - summary metrics - a daily timeline over the requested date range (summed across the campaign's ads) - optional demographic breakdowns  Breakdowns are fetched live from Meta, TikTok or LinkedIn at the campaign level (one call per dimension, no per-ad fan-out). So an agency dashboard gets campaign-level age/gender/placement/etc. without summing thousands of per-ad reads.  `campaignId` is the platform campaign id; pass `platform` when a campaign id could be ambiguous across platforms.  If no date range is provided, it defaults to the last 90 days. The date range is capped at 730 days max.  ### History  When an ad account connects, Zernio imports its last 90 days of metrics. `summary` and `daily` come from those synced metrics, so they hold no data for days before that.  Breakdowns and Google's impression share are read live from the platform over the requested range, so they are not limited by the import.  When the campaign belongs to an ad account on Meta, Google, Microsoft, Pinterest, LinkedIn, Snapchat, Reddit, X, TikTok or OpenAI, a range reaching further back answers `202` with `backfillPending: true` and the covered part. The older days are imported in the background; repeat the request until it returns 200.  How far back: 730 days on Meta, Google, Microsoft, Pinterest, LinkedIn and Snapchat, 400 on Reddit and X, 365 on TikTok and 360 on OpenAI. Other platforms never return `202`.  ### Google impression share  Google adds these under analytics.summary for the requested inclusive range:  - searchImpressionShare - searchBudgetLostImpressionShare - searchRankLostImpressionShare - searchTopImpressionShare - searchAbsoluteTopImpressionShare  These ratios are queried together without daily segmentation and cached for 10 minutes. Unavailable values are null. analytics.impressionShareCache reports cachedAt and stale independently of synced metrics. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**campaign_id** | **String** | Platform campaign id (platformCampaignId). | [required] |
**platform** | Option<**String**> | Disambiguate when the campaign id exists across platforms (e.g. facebook, instagram). |  |
**from_date** | Option<**String**> | Start of date range (YYYY-MM-DD). Defaults to 90 days ago. |  |
**to_date** | Option<**String**> | End of date range (YYYY-MM-DD). Defaults to today. Max 730-day range. |  |
**breakdowns** | Option<**String**> | Comma-separated breakdown dimensions.  - **Meta**: age, gender, country, publisher_platform, device_platform, region, platform_position, impression_device, video_asset, image_asset, body_asset, title_asset. - **TikTok**: gender, age, country (or country_code), publisher_platform (or platform), ac, language, placement. TikTok serves at most 365 days per breakdown, so a longer range is read over its last 365 days and `analytics.breakdownsRange` says which window. - **LinkedIn** (firmographics): job_title, job_function, seniority, industry, company, company_size, country, region. Rows carry the raw pivot `value` plus a resolved `name`. Aggregated over the whole range, delayed 12-24h, omitting segments with fewer than 3 events.  **Errors and gaps:**  - A known dimension the platform cannot break down by is listed in `analytics.unsupportedBreakdowns` instead of dropped (with guidance in `analytics.breakdownHints` where an alternative exists); the rest of the response is unchanged. - An unknown name returns 400. - A TikTok dimension that fails is listed in `analytics.breakdownErrors` and the response stays 200. - Metrics TikTok refuses for a dimension are listed in `analytics.breakdownDroppedMetrics`, and row values derived from them are null.  |  |

### Return type

[**models::CampaignAnalyticsResponse**](CampaignAnalyticsResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_tik_tok_smart_plus_material_report

> models::GetTikTokSmartPlusMaterialReport200Response get_tik_tok_smart_plus_material_report(account_id, ad_account_id, start_date, end_date, level, smart_plus_ad_ids, ad_group_ids, page, page_size)
Per-creative performance inside TikTok Smart+ ads

Breaks a Smart+ ad (or ad group) down by creative material, one row per Spark post, video or image, from TikTok's Smart+ material report. For a Spark post `tiktokItemId` is the TikTok post id.  ### Metrics  Conversion metrics are TikTok web (pixel) events. `purchases`, `purchaseValue` and `roas` come from Complete Payment, or from Place an Order (legacy ON_WEB_ORDER pixels) when that reports more; the two are never summed.  Metrics TikTok returns empty come back as null.  ### Rows  TikTok allows two dimensions per report, so rows are keyed by the Smart+ ad (`level=ad`) or by the ad group (`level=adGroup`), not both.  - At `level=ad` a row is identified by `smartPlusAdId` + `materialId`. - At `level=adGroup` a row is identified by `adGroupId` + `materialId`.  Each row appears once across all pages.  ### Sorting and paging  Rows are sorted by `spend` descending, then the Smart+ ad or ad group id, then `materialId`.  The full result is cached for 10 minutes per account, advertiser and query. So pages read within that window are consistent and `totalRows` counts distinct rows.  ### How rows are read  - When the unfiltered report fits one page (100 rows or fewer), it is served as is. - When the result spans more than one TikTok page, it is read per Smart+ ad (or ad group) listed on the advertiser, every status included. Those reads can return more rows than TikTok's unfiltered report declares, so `totalRows` can be larger than that count.  ### Short reads  Each TikTok read is checked against the row count it declares itself, and a short read is retried once.  - A shortfall of at most 2 rows (or 1% of the rows, whichever is more) is served with `missingRows` set to that number. - A larger one answers 502 instead of a short result. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | A tiktok or tiktokads account ID | [required] |
**ad_account_id** | **String** | TikTok advertiser ID | [required] |
**start_date** | **String** | YYYY-MM-DD, in the advertiser's time zone | [required] |
**end_date** | **String** | YYYY-MM-DD, on or after startDate | [required] |
**level** | Option<**String**> | Key each row by Smart+ ad or by ad group |  |[default to ad]
**smart_plus_ad_ids** | Option<**String**> | Comma-separated Smart+ ad ids to filter by (up to 100) |  |
**ad_group_ids** | Option<**String**> | Comma-separated ad group ids to filter by (up to 100) |  |
**page** | Option<**i32**> |  |  |[default to 1]
**page_size** | Option<**i32**> |  |  |[default to 100]

### Return type

[**models::GetTikTokSmartPlusMaterialReport200Response**](getTikTokSmartPlusMaterialReport_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_local_services_lead_conversations

> models::ListLocalServicesLeadConversations200Response list_local_services_lead_conversations(lead_id, account_id, ad_account_id, customer_id, page_token)
List lead conversations

Shows the calls (with recordings) and messages exchanged with one Google Local Services lead, oldest first.  Conversation entries of one Local Services lead: phone calls (duration, recording URL) and messages (text, attachment URLs), oldest first. Read live from `local_services_lead_conversation`, always scoped to a single lead. Call-recording URLs require read access on the Google Ads account. Draws on the shared Google Ads operations budget.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**lead_id** | **String** | Numeric lead id from /v1/ads/local-services/leads. | [required] |
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Defaults to the account's connected customer. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |
**page_token** | Option<**String**> | Cursor from paging.nextPageToken of the previous page. |  |

### Return type

[**models::ListLocalServicesLeadConversations200Response**](listLocalServicesLeadConversations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_local_services_leads

> models::ListLocalServicesLeads200Response list_local_services_leads(account_id, ad_account_id, customer_id, from_date, to_date, lead_type, lead_status, charged_only, page_token)
Google Local Services Ads leads

Lists the calls, messages and bookings your Google Local Services Ads generated, newest first.  Leads (phone calls, messages, bookings) are read live from Google's `local_services_lead` resource.  - No persistence: Google is the source of truth, and lead/credit statuses keep changing server-side. - Google never returns healthcare-category leads. - `WIPED_OUT` leads arrive with contact erased (`contact` is null). - Draws on the shared Google Ads operations budget. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Defaults to the account's connected customer. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |
**from_date** | Option<**String**> | Leads created at/after this day. |  |
**to_date** | Option<**String**> | Leads created at/before this day. |  |
**lead_type** | Option<**String**> |  |  |
**lead_status** | Option<**String**> | Google LocalServicesLeadStatus enum value (e.g. NEW, BOOKED, WIPED_OUT). |  |
**charged_only** | Option<**bool**> | true = only leads Google charged for. |  |
**page_token** | Option<**String**> | Cursor from paging.nextPageToken of the previous page. |  |

### Return type

[**models::ListLocalServicesLeads200Response**](listLocalServicesLeads_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_ad_insights

> models::QueryAdInsights200Response query_ad_insights(account_id, object_id, query, ad_account_id, report_type, data_level, dimensions, metrics, page, page_size, customer_id, page_token, level, fields, breakdowns, action_breakdowns, action_attribution_windows, action_report_time, use_unified_attribution_setting, filtering, date_preset, from_date, to_date, time_increment, limit, after)
Flexible live insights query

Runs a custom performance query against Meta, Google Ads or TikTok and returns the platform's rows as is, for reports the fixed endpoints don't cover. The account's platform picks the contract.  ### Meta (facebook/instagram)  Forwards caller-chosen `fields`, `breakdowns` and `filtering` to any Meta insights node and returns Meta's rows verbatim.  - `objectId` (required) selects the node. - `level` sets row granularity.  Semantic validation is Meta's: an unknown field or invalid breakdown combination returns a 400 carrying Meta's message. For long ranges or agency-scale accounts, prefer the async variant (POST /v1/ads/insights/reports).  ### Google Ads (googleads)  Raw GAQL passthrough. Send any read-only GAQL SELECT via `query` (campaign/keyword/search-term/geo/demographic/asset/shopping resources, `change_event`, any `segments.*`). Rows come back verbatim (camelCase, counters as strings).  - Results are paged at a fixed 10,000 rows; follow `paging.nextPageToken` with `pageToken`. - `adAccountId` (alias `customerId`) is only needed when the connection has several Google Ads accounts.  Semantic validation is Google's: an invalid query returns a 400 carrying Google's message (note: selecting `segments.date` requires a finite date filter).  #### GAQL version  Queries run against Google Ads API **v25**, so write GAQL against the v25 field reference. One exception is translated for backward compatibility:  - The legacy `campaign.start_date` / `campaign.end_date` (removed by Google in v23) are rewritten to `campaign.start_date_time` / `campaign.end_date_time`. - Rows still carry `campaign.startDate` / `campaign.endDate` as `YYYY-MM-DD`. - In WHERE, `=`, `<`, `<=`, `>`, `>=`, `BETWEEN` and `IS [NOT] NULL` against a `'YYYY-MM-DD'` literal are translated; any other form returns Google's 400.  New code should select the `_date_time` fields directly.  ### TikTok (tiktok/tiktokads)  Passthrough of TikTok's synchronous report (`/report/integrated/get/`). Send:  - `adAccountId` - `dataLevel` - `dimensions` - `metrics` - `fromDate`/`toDate` (TikTok caps the span at 365 days) - optionally `filtering`, in the same `[{\"field\", \"operator\", \"value\"}]` shape as Meta (operator is TikTok's `filter_type`, e.g. `IN`; array values are JSON-encoded for TikTok)  Rows come back verbatim as `{ dimensions, metrics }` with page-number paging.  #### De-duplicated reach across a set of campaigns, ad groups or ads  Filter the set and group by `country_code` instead of the entity id. TikTok then counts each person once across the whole set and range, per country.  Example, two campaigns for a month:  `dataLevel=AUCTION_CAMPAIGN&dimensions=country_code&metrics=reach,impressions,frequency&fromDate=2026-09-01&toDate=2026-09-30&filtering=[{\"field\":\"campaign_ids\",\"operator\":\"IN\",\"value\":[\"1876574798182050\",\"1876575504573650\"]}]`  - For a set of ads use `dataLevel=AUCTION_AD` with `ad_ids`. - A filter on a finer entity than `dataLevel` (e.g. `ad_ids` at `AUCTION_CAMPAIGN`) returns 400: TikTok would otherwise widen it to every parent entity containing those ids. - `AUCTION_ADVERTISER` rejects entity filters.  When the set delivers in several countries, reach is per country: summing the rows counts a person reached in two countries twice. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant); its platform selects the Meta, Google or TikTok contract. | [required] |
**object_id** | Option<**String**> | Meta only (required there): insights node (act_<n>, campaign id, ad set id or ad id). |  |
**query** | Option<**String**> | Google only (required there): the GAQL SELECT statement to run. |  |
**ad_account_id** | Option<**String**> | Google: platform ad account ID (Google customer ID, digits only) when the connection has several Google Ads accounts. TikTok (required there): the advertiser id. |  |
**report_type** | Option<**String**> | TikTok only: report_type. |  |[default to BASIC]
**data_level** | Option<**String**> | TikTok only (required there): data_level. |  |
**dimensions** | Option<**String**> | TikTok only (required there): 1-4 comma-separated TikTok dimensions (e.g. country_code, campaign_id, stat_time_day). |  |
**metrics** | Option<**String**> | TikTok only (required there): comma-separated TikTok metrics (e.g. reach,impressions,frequency,spend). |  |
**page** | Option<**i32**> | TikTok only: page number. |  |[default to 1]
**page_size** | Option<**i32**> | TikTok only: rows per page. |  |[default to 100]
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |
**page_token** | Option<**String**> | Google only: cursor from paging.nextPageToken of the previous page. |  |
**level** | Option<**String**> | Row granularity |  |
**fields** | Option<**String**> | Comma-separated Graph insights fields (e.g. spend,impressions,frequency,website_purchase_roas). Omitted = Meta's default set. |  |
**breakdowns** | Option<**String**> | Meta only: comma-separated Graph breakdowns (e.g. age,gender or publisher_platform). Returns 400 on TikTok (add the breakdown to dimensions with reportType=AUDIENCE, e.g. dimensions=campaign_id,placement) and on Google (select segments.* in the query). |  |
**action_breakdowns** | Option<**String**> | Comma-separated Graph action breakdowns; segments the actions[] arrays in each row. Pass `none` to clear Meta's default action_type breakdown, required to combine some non-action breakdowns such as instagram_ads_follow_type (otherwise Meta returns a (#100) invalid-combination error). |  |
**action_attribution_windows** | Option<**String**> | Comma-separated Meta attribution windows. Action values are returned keyed per window. |  |
**action_report_time** | Option<**String**> | When actions are counted: impression, conversion or mixed. |  |
**use_unified_attribution_setting** | Option<**bool**> | Use the ad sets' own attribution settings for action counting. |  |
**filtering** | Option<**String**> | JSON array of filter objects: [{\"field\", \"operator\", \"value\"}]. Applied server-side by Meta or TikTok (TikTok fields e.g. campaign_ids, adgroup_ids, ad_ids). |  |
**date_preset** | Option<**String**> | Meta date_preset (e.g. last_7d, last_30d, this_month). Mutually exclusive with fromDate/toDate. |  |
**from_date** | Option<**String**> | Start of range (YYYY-MM-DD); requires toDate. Required on TikTok. |  |
**to_date** | Option<**String**> | End of range (YYYY-MM-DD); requires fromDate. |  |
**time_increment** | Option<**String**> | Days per row (1-90), monthly, or all_days. |  |
**limit** | Option<**i32**> | Rows per page |  |[default to 25]
**after** | Option<**String**> | Cursor from paging.after of the previous page. |  |

### Return type

[**models::QueryAdInsights200Response**](queryAdInsights_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

