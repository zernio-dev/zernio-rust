# \InstagramApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_instagram_audio**](InstagramApi.md#get_instagram_audio) | **GET** /v1/accounts/{accountId}/instagram/audio/{audioId} | Get Instagram audio metadata
[**get_instagram_business_discovery**](InstagramApi.md#get_instagram_business_discovery) | **GET** /v1/accounts/{accountId}/instagram/business-discovery | Look up a public Instagram Business account
[**get_instagram_mentioned_comment**](InstagramApi.md#get_instagram_mentioned_comment) | **GET** /v1/accounts/{accountId}/instagram/mentions/comments/{commentId} | Get a comment that mentions an Instagram account
[**get_instagram_mentioned_media**](InstagramApi.md#get_instagram_mentioned_media) | **GET** /v1/accounts/{accountId}/instagram/mentions/media/{mediaId} | Get a post that mentions an Instagram account in its caption
[**get_instagram_publishing_limit**](InstagramApi.md#get_instagram_publishing_limit) | **GET** /v1/accounts/{accountId}/instagram/publishing-limit | Get Instagram publishing limit
[**get_instagram_story_insights**](InstagramApi.md#get_instagram_story_insights) | **GET** /v1/accounts/{accountId}/instagram/stories/{storyId}/insights | Get Instagram story insights
[**list_instagram_collaboration_invites**](InstagramApi.md#list_instagram_collaboration_invites) | **GET** /v1/accounts/{accountId}/instagram/collaboration-invites | List the collaboration invites an Instagram account received
[**list_instagram_live_media**](InstagramApi.md#list_instagram_live_media) | **GET** /v1/accounts/{accountId}/instagram/live-media | List the live broadcasts of an Instagram account
[**list_instagram_media_collaborators**](InstagramApi.md#list_instagram_media_collaborators) | **GET** /v1/accounts/{accountId}/instagram/media/{mediaId}/collaborators | List the collaborators of an Instagram post
[**list_instagram_stories**](InstagramApi.md#list_instagram_stories) | **GET** /v1/accounts/{accountId}/instagram/stories | List active Instagram stories
[**list_instagram_tagged_media**](InstagramApi.md#list_instagram_tagged_media) | **GET** /v1/accounts/{accountId}/instagram/tags | List the posts an Instagram account is tagged in
[**respond_to_instagram_collaboration_invite**](InstagramApi.md#respond_to_instagram_collaboration_invite) | **POST** /v1/accounts/{accountId}/instagram/collaboration-invites/{mediaId} | Accept or decline an Instagram collaboration invite
[**search_instagram_audio**](InstagramApi.md#search_instagram_audio) | **GET** /v1/accounts/{accountId}/instagram/audio | Search Instagram audio
[**search_instagram_hashtag**](InstagramApi.md#search_instagram_hashtag) | **GET** /v1/accounts/{accountId}/instagram/hashtag-search | Search public Instagram media by hashtag



## get_instagram_audio

> models::GetInstagramAudio200Response get_instagram_audio(account_id, audio_id)
Get Instagram audio metadata

Fetch one audio asset's metadata by ID. Use it to re-validate a stored `audioId` before a scheduled Reel publishes, or to refresh the preview `downloadUrl` (Meta expires preview URLs after roughly 1.5 days).  Only tracks Meta licenses for third-party apps resolve. The id of a song picked in the Instagram app that is not in that catalog returns a 400 naming `audioId`, as a removed track does.  Same connection requirement as the search endpoint: Facebook-Login Instagram accounts only. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of the Instagram account | [required] |
**audio_id** | **String** | Instagram audio asset ID | [required] |

### Return type

[**models::GetInstagramAudio200Response**](getInstagramAudio_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_instagram_business_discovery

> models::InstagramBusinessDiscovery get_instagram_business_discovery(account_id, username, limit)
Look up a public Instagram Business account

Returns the public profile and most recent media of any Instagram Business or Creator account, looked up by username through one of your connected Instagram accounts. Useful for competitor and market research. Personal accounts and private accounts cannot be looked up.  Requires an Instagram account connected via **Facebook Login**. Meta serves business discovery on graph.facebook.com only, so accounts connected with classic Instagram Login receive a 400 (`instagram_business_discovery_requires_facebook_login`) and must be reconnected through Facebook Login. Any one such account can look up any public Business or Creator handle.  To reconnect, call `GET /v1/connect/instagram` with `loginMethod=facebook_login` and `reconnectAccountId`, or use \"Switch to Facebook Login\" in the account's menu on the dashboard's Connections.  `likeCount` is null when the owner hides like counts.  Media URLs are temporary, and fields Meta does not return come back as null, never omitted.  Lookups count toward your workspace's [rate limit](https://docs.zernio.com/guides/rate-limits). Meta's [Platform Rate Limits](https://developers.facebook.com/docs/graph-api/overview/rate-limiting/) also apply. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |
**username** | **String** | Instagram handle to look up, with or without the leading @. Case-insensitive. | [required] |
**limit** | Option<**i32**> | How many of the most recent media to return. |  |[default to 12]

### Return type

[**models::InstagramBusinessDiscovery**](InstagramBusinessDiscovery.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_instagram_mentioned_comment

> models::InstagramMentionedComment get_instagram_mentioned_comment(account_id, comment_id)
Get a comment that mentions an Instagram account

Returns a comment in which another Instagram user @mentioned the connected account, with the post it was left on.  Meta sends the comment ID in its mention notification and offers no list of mentions, so this reads one mention by ID. Meta answers an error when comments are disabled on that post.  ### Requires Facebook Login  The Instagram account must be connected via **Facebook Login**. Meta serves mentions on graph.facebook.com only.  Accounts connected with classic Instagram Login receive a 400 (`instagram_mentions_require_facebook_login`) and must be reconnected through Facebook Login.  To reconnect, call `GET /v1/connect/instagram` with `loginMethod=facebook_login` and `reconnectAccountId`, or use \"Switch to Facebook Login\" in the account's menu on the dashboard's Connections. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |
**comment_id** | **String** | Instagram comment ID of the comment that mentions the account (digits only). | [required] |

### Return type

[**models::InstagramMentionedComment**](InstagramMentionedComment.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_instagram_mentioned_media

> models::InstagramMentionedMedia get_instagram_mentioned_media(account_id, media_id)
Get a post that mentions an Instagram account in its caption

Returns a post in which another Instagram user @mentioned the connected account in the caption. Meta sends the media ID in its mention notification and offers no list of mentions, so this reads one mention by ID. Mentions in Stories are not supported by Meta.  Requires an Instagram account connected via **Facebook Login**. Meta serves mentions on graph.facebook.com only, so accounts connected with classic Instagram Login receive a 400 (`instagram_mentions_require_facebook_login`) and must be reconnected through Facebook Login.  To reconnect, call `GET /v1/connect/instagram` with `loginMethod=facebook_login` and `reconnectAccountId`, or use \"Switch to Facebook Login\" in the account's menu on the dashboard's Connections. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |
**media_id** | **String** | Instagram media ID of the post that mentions the account (digits only). | [required] |

### Return type

[**models::InstagramMentionedMedia**](InstagramMentionedMedia.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_instagram_publishing_limit

> models::GetInstagramPublishingLimit200Response get_instagram_publishing_limit(account_id)
Get Instagram publishing limit

Returns the account's remaining content-publishing quota for Instagram's rolling 24-hour window, so you can pace publishing and warn before the cap is reached.  `quotaUsage` counts containers published since the start of the window. Always compare against the returned `quotaTotal` rather than hardcoding a number: Meta's prose documentation and the live API disagree on the value, and the live value is authoritative. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of the Instagram account | [required] |

### Return type

[**models::GetInstagramPublishingLimit200Response**](getInstagramPublishingLimit_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_instagram_story_insights

> models::GetInstagramStoryInsights200Response get_instagram_story_insights(account_id, story_id)
Get Instagram story insights

Returns metrics for a single story. The `source` field discriminates between four states:  - `live`: fetched from Meta in real time (story is still active) - `archived`: the story has expired and Zernio archived it while it was live. Metrics are the last archived reading, raised to Meta's final numbers when its `story_insights` webhook arrived (which also adds the tap breakdown). - `cached`: fetched from a persisted `story_insights` webhook payload (story has expired and was not archived) - `unavailable`: story has expired, was not archived, and Meta sent no `story_insights` webhook for it  Meta sends that webhook most reliably for accounts connected with Facebook Login or with their linked Facebook Page connected. So read insights while the story is live if you need final numbers.  Meta can report an expired story as an empty successful result rather than an error. So an expired story resolves to `archived`, `cached` or `unavailable` even though the upstream request itself succeeded.  ### Field semantics  Field semantics follow Meta's API.  - Counts below 5 may be returned as 0 due to Meta's privacy floor on small audiences. - The `navigation` field is the sum of `tapsForward + tapsBack + exits + swipesForward`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The Instagram account ID | [required] |
**story_id** | **String** | The Instagram media ID of the story. | [required] |

### Return type

[**models::GetInstagramStoryInsights200Response**](getInstagramStoryInsights_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_instagram_collaboration_invites

> models::ListInstagramCollaborationInvites200Response list_instagram_collaboration_invites(account_id, limit, cursor)
List the collaboration invites an Instagram account received

Returns the pending invites to co-author other accounts' feed posts, Reels and carousels. Stories are not supported.  Cursor-paginated: pass `nextCursor` as `cursor` to read the next page.  Requires Facebook Login. Instagram Login accounts get a 400 (`instagram_collaboration_invites_require_facebook_login`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |
**limit** | Option<**i32**> | Page size. |  |[default to 25]
**cursor** | Option<**String**> | The `nextCursor` of the previous page. |  |

### Return type

[**models::ListInstagramCollaborationInvites200Response**](listInstagramCollaborationInvites_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_instagram_live_media

> models::ListInstagramLiveMedia200Response list_instagram_live_media(account_id)
List the live broadcasts of an Instagram account

Returns the live videos the connected Instagram account is broadcasting right now.  Meta only returns broadcasts in progress at the time of the request, so the list is empty when nothing is live (a 200, not an error).  Pair the returned `id` with comments flagged as live (the live_comments webhook field) or with a `live_comment` comment automation.  ### Requires Facebook Login  The Instagram account must be connected via **Facebook Login**. Meta documents the live_media edge on graph.facebook.com only.  Accounts connected with classic Instagram Login receive a 400 (`instagram_live_media_requires_facebook_login`) and must be reconnected through Facebook Login.  To reconnect, call `GET /v1/connect/instagram` with `loginMethod=facebook_login` and `reconnectAccountId`, or use \"Switch to Facebook Login\" in the account's menu on the dashboard's Connections. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |

### Return type

[**models::ListInstagramLiveMedia200Response**](listInstagramLiveMedia_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_instagram_media_collaborators

> models::ListInstagramMediaCollaborators200Response list_instagram_media_collaborators(account_id, media_id)
List the collaborators of an Instagram post

Returns the accounts invited as collaborators on one of the connected account's own posts (feed image, Reel or carousel), with whether each invitation was accepted or is still pending. Use it to check who accepted a collab post after publishing it.  Requires an Instagram account connected via **Facebook Login**. Meta serves this edge on graph.facebook.com only, so accounts connected with classic Instagram Login receive a 400 (`instagram_collaborators_require_facebook_login`) and must be reconnected through Facebook Login.  To reconnect, call `GET /v1/connect/instagram` with `loginMethod=facebook_login` and `reconnectAccountId`, or use \"Switch to Facebook Login\" in the account's menu on the dashboard's Connections.  Meta returns at most 5 collaborators and only those who allow collaborator tagging. A post without collaborators returns an empty list. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |
**media_id** | **String** | Instagram media ID of a post published by this account (digits only, e.g. the platformPostId of a published post). | [required] |

### Return type

[**models::ListInstagramMediaCollaborators200Response**](listInstagramMediaCollaborators_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_instagram_stories

> models::ListInstagramStories200Response list_instagram_stories(account_id, include_expired, limit)
List active Instagram stories

Returns the IG Business/Creator account's currently-active stories. Meta keeps stories live for 24h.  Pass `includeExpired=true` to also get the stories Zernio archived before they expired: their media is copied into Zernio storage while the story is live, so `mediaUrl` and `thumbnailUrl` keep working after Meta deletes the story.  Archiving needs the insights permission and covers stories posted since the account was connected (hourly readings, a final one at 23h, then Meta's end-of-story numbers when its webhook arrives).  Limitations propagated from Meta (these are NOT bugs): - 24h window only - Live videos excluded - Reshared stories not returned - `mediaUrl` may be null if Meta flagged the story for copyright - `caption`, `likeCount`, `commentsCount` do not apply to story media 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The Instagram account ID | [required] |
**include_expired** | Option<**bool**> | Also return archived stories that are no longer live, newest first after the live ones. Every item then carries `expired` and `metrics`. |  |[default to false]
**limit** | Option<**i32**> | Maximum number of archived stories to read when `includeExpired=true` (live stories are always all returned). |  |[default to 100]

### Return type

[**models::ListInstagramStories200Response**](listInstagramStories_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_instagram_tagged_media

> models::ListInstagramTaggedMedia200Response list_instagram_tagged_media(account_id, limit, cursor)
List the posts an Instagram account is tagged in

Returns the media where other Instagram users photo-tagged the connected account, newest first. Private media is never returned.  Cursor-paginated: pass `nextCursor` from the previous response as `cursor` to read the next page. `nextCursor` is null when there are no more pages. Meta does not say whether a page is the last one, so the final page can come back empty with `nextCursor` null.  Requires an Instagram account connected via **Facebook Login**. Meta does not give Instagram Login access to tagging, so accounts connected with classic Instagram Login receive a 400 (`instagram_tagged_media_requires_facebook_login`) and must be reconnected through Facebook Login.  To reconnect, call `GET /v1/connect/instagram` with `loginMethod=facebook_login` and `reconnectAccountId`, or use \"Switch to Facebook Login\" in the account's menu on the dashboard's Connections. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |
**limit** | Option<**i32**> | Page size. |  |[default to 25]
**cursor** | Option<**String**> | The `nextCursor` of the previous page. |  |

### Return type

[**models::ListInstagramTaggedMedia200Response**](listInstagramTaggedMedia_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## respond_to_instagram_collaboration_invite

> models::RespondToInstagramCollaborationInvite200Response respond_to_instagram_collaboration_invite(account_id, media_id, respond_to_instagram_collaboration_invite_request)
Accept or decline an Instagram collaboration invite

Accepts or declines a pending collaboration invite. Accepting shows the post on the account's profile as a co-author.  Meta allows 50 responses per account every 24 hours.  Requires Facebook Login. Instagram Login accounts get a 400 (`instagram_collaboration_invites_require_facebook_login`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |
**media_id** | **String** | The `mediaId` of a pending invite (digits only). | [required] |
**respond_to_instagram_collaboration_invite_request** | [**RespondToInstagramCollaborationInviteRequest**](RespondToInstagramCollaborationInviteRequest.md) |  | [required] |

### Return type

[**models::RespondToInstagramCollaborationInvite200Response**](respondToInstagramCollaborationInvite_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## search_instagram_audio

> models::SearchInstagramAudio200Response search_instagram_audio(account_id, audio_type, q)
Search Instagram audio

Search Instagram's audio catalog (licensed music or original sounds), or list what is currently trending by omitting `q`. Returns up to ~30 assets; Meta exposes no pagination on this edge.  Pass the returned `audioId` as `platformSpecificData.audioConfiguration.audioId` when creating a Reel to publish it with that track.  The catalog is narrower than the Instagram app's: Meta's API only offers tracks licensed for third-party apps, for every account type. A song you can pick in the app may be missing from the results.  Requires an Instagram account connected via **Facebook Login**. Meta hosts this catalog on graph.facebook.com only, so accounts connected with classic Instagram Login receive a 400 (`instagram_audio_requires_facebook_login`) and must be reconnected through Facebook Login.  To reconnect, call `GET /v1/connect/instagram` with `loginMethod=facebook_login` and `reconnectAccountId`, or use \"Switch to Facebook Login\" in the account's menu on the dashboard's Connections. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of the Instagram account | [required] |
**audio_type** | **String** | Catalog to search: licensed music or original sounds from Reels. | [required] |
**q** | Option<**String**> | Search keywords. Omit to get the current trending list. |  |

### Return type

[**models::SearchInstagramAudio200Response**](searchInstagramAudio_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## search_instagram_hashtag

> models::InstagramHashtagResearch search_instagram_hashtag(account_id, hashtag, limit)
Search public Instagram media by hashtag

Resolves a hashtag to its Instagram hashtag ID, then returns the top and the recent public media carrying it, read through one of your connected Instagram accounts. Useful for trend, content and competitor research.  Requires an Instagram account connected via **Facebook Login**. Meta serves hashtag search on graph.facebook.com only, so accounts connected with classic Instagram Login receive a 400 (`instagram_hashtag_search_requires_facebook_login`) and must be reconnected through Facebook Login.  To reconnect, call `GET /v1/connect/instagram` with `loginMethod=facebook_login` and `reconnectAccountId`, or use \"Switch to Facebook Login\" in the account's menu on the dashboard's Connections.  **Weekly limit:** Meta lets one Instagram account search at most 30 unique hashtags in a rolling 7 days.  - Searching a hashtag again inside the window does not count twice. - `recentlySearchedCount` shows how much of the budget is used. - Past the limit the request answers 429   `instagram_hashtag_search_limit_reached` until older searches leave   the window. - Another connected account has its own budget.  `recentMedia` only holds media published in the last 24 hours. Meta returns no media for hashtags it considers sensitive or offensive, and never returns the author's username. Media URLs are temporary. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of a connected Instagram account (Facebook Login). | [required] |
**hashtag** | **String** | One hashtag: letters, digits or \"_\", with or without the leading #. Case-insensitive. | [required] |
**limit** | Option<**i32**> | How many media to return in each of topMedia and recentMedia. |  |[default to 24]

### Return type

[**models::InstagramHashtagResearch**](InstagramHashtagResearch.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

