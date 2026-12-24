# \AutomationsApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**activate_automation**](AutomationsApi.md#activate_automation) | **POST** /v1/automations/{automationId}/activate | Turn an automation on
[**approve_automation_approval**](AutomationsApi.md#approve_automation_approval) | **POST** /v1/automations/{automationId}/approvals/{approvalId}/approve | Approve an approval request
[**backtest_automation**](AutomationsApi.md#backtest_automation) | **POST** /v1/automations/{automationId}/backtest | Backtest a saved automation
[**backtest_automation_draft**](AutomationsApi.md#backtest_automation_draft) | **POST** /v1/automations/backtest | Backtest an unsaved automation
[**create_automation**](AutomationsApi.md#create_automation) | **POST** /v1/automations | Create an automation
[**create_automation_template**](AutomationsApi.md#create_automation_template) | **POST** /v1/automations/templates | Create an automation template
[**delete_ai_provider_key**](AutomationsApi.md#delete_ai_provider_key) | **DELETE** /v1/me/ai-providers/{provider} | Remove an AI provider key
[**delete_automation**](AutomationsApi.md#delete_automation) | **DELETE** /v1/automations/{automationId} | Delete an automation
[**delete_automation_template**](AutomationsApi.md#delete_automation_template) | **DELETE** /v1/automations/templates/{templateId} | Delete an automation template
[**get_automation**](AutomationsApi.md#get_automation) | **GET** /v1/automations/{automationId} | Get an automation
[**get_automation_approval**](AutomationsApi.md#get_automation_approval) | **GET** /v1/automations/{automationId}/approvals/{approvalId} | Get an approval request
[**get_automation_catalog**](AutomationsApi.md#get_automation_catalog) | **GET** /v1/automations/catalog | Get the automations catalog
[**get_automation_controls**](AutomationsApi.md#get_automation_controls) | **GET** /v1/automations/controls | Get automation controls
[**get_automation_run**](AutomationsApi.md#get_automation_run) | **GET** /v1/automations/{automationId}/runs/{runId} | Get one run of an automation
[**get_automation_template**](AutomationsApi.md#get_automation_template) | **GET** /v1/automations/templates/{templateId} | Get an automation template
[**get_automation_test_sample**](AutomationsApi.md#get_automation_test_sample) | **GET** /v1/automations/{automationId}/test/sample | Get a sample test body for an automation
[**get_shared_automation_template**](AutomationsApi.md#get_shared_automation_template) | **GET** /v1/automations/templates/shared/{shareToken} | Get a shared automation template
[**get_zernio_automation_template**](AutomationsApi.md#get_zernio_automation_template) | **GET** /v1/automations/templates/zernio/{templateId} | Get a Zernio automation template
[**install_automation_template**](AutomationsApi.md#install_automation_template) | **POST** /v1/automations/templates/{templateId}/install | Install an automation template
[**install_shared_automation_template**](AutomationsApi.md#install_shared_automation_template) | **POST** /v1/automations/templates/shared/{shareToken}/install | Install a shared automation template
[**install_zernio_automation_template**](AutomationsApi.md#install_zernio_automation_template) | **POST** /v1/automations/templates/zernio/{templateId}/install | Install a Zernio automation template
[**list_ai_provider_keys**](AutomationsApi.md#list_ai_provider_keys) | **GET** /v1/me/ai-providers | List AI provider keys
[**list_automation_actions**](AutomationsApi.md#list_automation_actions) | **GET** /v1/automations/actions | List automation actions
[**list_automation_approvals**](AutomationsApi.md#list_automation_approvals) | **GET** /v1/automations/{automationId}/approvals | List an automation's approval requests
[**list_automation_checks**](AutomationsApi.md#list_automation_checks) | **GET** /v1/automations/{automationId}/checks | List an automation's checks
[**list_automation_runs**](AutomationsApi.md#list_automation_runs) | **GET** /v1/automations/{automationId}/runs | List an automation's runs
[**list_automation_templates**](AutomationsApi.md#list_automation_templates) | **GET** /v1/automations/templates | List automation templates
[**list_automations**](AutomationsApi.md#list_automations) | **GET** /v1/automations | List automations
[**pause_automation**](AutomationsApi.md#pause_automation) | **POST** /v1/automations/{automationId}/pause | Turn an automation off
[**preview_automation**](AutomationsApi.md#preview_automation) | **POST** /v1/automations/{automationId}/preview | Preview a saved automation
[**preview_automation_draft**](AutomationsApi.md#preview_automation_draft) | **POST** /v1/automations/preview | Preview an unsaved automation
[**reject_automation_approval**](AutomationsApi.md#reject_automation_approval) | **POST** /v1/automations/{automationId}/approvals/{approvalId}/reject | Reject an approval request
[**set_ai_provider_key**](AutomationsApi.md#set_ai_provider_key) | **PUT** /v1/me/ai-providers/{provider} | Set an AI provider key
[**take_over_automation**](AutomationsApi.md#take_over_automation) | **POST** /v1/automations/{automationId}/take-over | Take over an automation
[**test_automation**](AutomationsApi.md#test_automation) | **POST** /v1/automations/{automationId}/test | Test an automation on a sample event
[**update_ai_provider_fallback**](AutomationsApi.md#update_ai_provider_fallback) | **PATCH** /v1/me/ai-providers | Let members use the workspace's AI keys
[**update_automation**](AutomationsApi.md#update_automation) | **PATCH** /v1/automations/{automationId} | Edit an automation
[**update_automation_ad_account_controls**](AutomationsApi.md#update_automation_ad_account_controls) | **PATCH** /v1/automations/controls/ad-accounts | Update one ad account's controls
[**update_automation_controls**](AutomationsApi.md#update_automation_controls) | **PATCH** /v1/automations/controls | Turn every ad automation off or on
[**update_automation_template**](AutomationsApi.md#update_automation_template) | **PATCH** /v1/automations/templates/{templateId} | Update an automation template



## activate_automation

> models::CreateAutomation201Response activate_automation(automation_id)
Turn an automation on

An ad rule's first check runs right away.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |

### Return type

[**models::CreateAutomation201Response**](createAutomation_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## approve_automation_approval

> models::GetAutomationApproval200Response approve_automation_approval(automation_id, approval_id, automation_approval_decision)
Approve an approval request

Approves a pending request, so the automation acts on each change it holds. Each change is checked again first, and one that no longer applies is skipped.  Only the approvers the automation names now can decide, matched by the email of the user behind the API key. A request already decided, expired or cancelled is refused with nothing changed.  Each applied or failed change fires `automation.action.applied` or `automation.action.failed`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**approval_id** | **String** |  | [required] |
**automation_approval_decision** | Option<[**AutomationApprovalDecision**](AutomationApprovalDecision.md)> |  |  |

### Return type

[**models::GetAutomationApproval200Response**](getAutomationApproval_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## backtest_automation

> models::AutomationBacktest backtest_automation(automation_id, days)
Backtest a saved automation

What a saved automation would have done over the last `days` days, replayed on stored daily metrics. Nothing is changed.  Each day lists what it would have done. Its own changes carry into later days, but the metrics stay what really happened. `notes` says what the replay could not know.  Only ad automations can be backtested, on at most 5,000 ads. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**days** | Option<**i32**> | How many whole days before today to replay. Today is not replayed. |  |[default to 30]

### Return type

[**models::AutomationBacktest**](AutomationBacktest.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## backtest_automation_draft

> models::AutomationBacktest backtest_automation_draft(create_automation_request, days)
Backtest an unsaved automation

Replays an automation over past days on stored daily metrics, without saving it or changing anything. It refuses what saving would refuse.  Each day lists what it would have done. Its own changes carry into later days, but the metrics stay what really happened. `notes` says what the replay could not know.  Only ad automations can be backtested, on at most 5,000 ads.  The draft can instead be sent as `name` and an automation `graph` (`AutomationGraph`), replayed exactly as its own shape would be. A comment to DM or flow graph is refused (`not_supported`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_automation_request** | [**CreateAutomationRequest**](CreateAutomationRequest.md) |  | [required] |
**days** | Option<**i32**> | How many whole days before today to replay. Today is not replayed. |  |[default to 30]

### Return type

[**models::AutomationBacktest**](AutomationBacktest.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_automation

> models::CreateAutomation201Response create_automation(create_automation_request, idempotency_key)
Create an automation

Creates an automation. Its trigger picks the kind:  - **Ad rule**: a `schedule` over campaigns, ad sets, ads, Google keywords or Google search terms, with metric `conditions` and ad `steps`. It stays paused unless `status` is `active`; preview it first with `POST /v1/automations/preview`. - **Event**: a Zernio event in `trigger.type`, such as `post.failed`, with notify steps. It is on unless `status` is `paused`. - **Scheduled**: a `schedule` over a profile's posts, with notify steps and an optional boost. It is on unless `status` is `paused`. - **Sequence**: an `enrollment` trigger on one messaging account, with message steps sent over time. It is on unless `status` is `draft`. It needs what `/v1/sequences` needs: inbox access and a key with the `messages` group. - **Comment to DM**: a comment door in `trigger.type`, such as `comment.keyword`, with a `graph` of the shapes `/v1/comment-automations` holds. It is on unless `status` is `paused`, and needs what `/v1/comment-automations` needs. A post that already has an active automation is a 409. - **Flow** (`kind` is `workflow`): a flow trigger such as `inbound_message` (or a `graph` whose trigger node names it) on one account, with the builder's `graph`. It is a draft unless `status` is `active`, which needs a complete graph; `paused` is refused. It needs inbox access and a full-access key.  Any automation can instead be sent as `name`, `status` and an automation `graph` (`AutomationGraph`; ad rules, event and scheduled automations and sequences answer with it too). The graph's trigger picks the kind, and it is saved exactly as its own shape would be.  A comment to DM or flow sent as an automation graph is refused (`not_supported`).  Everything an automation cannot hold is refused at once: the 400 lists every problem with its JSON path in `details.problems`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_automation_request** | [**CreateAutomationRequest**](CreateAutomationRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::CreateAutomation201Response**](createAutomation_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_automation_template

> models::CreateAutomationTemplate201Response create_automation_template(create_automation_template_request, idempotency_key)
Create an automation template

Saves a reusable setup of one or more automations (up to 20) that your team, or anyone you share it with, can install. Start from your own automations, one of Zernio's templates, a shared template, or definitions sent as they are.  Nothing tied to one account is kept. Ad accounts, a trigger's profile and accounts, and alert destinations become `inputs` that each install fills. Campaign ids, id filters, dates and approval steps are dropped.  From one of Zernio's templates, each threshold and budget or bid amount also becomes an input, with the template's own value as its default.  A template that would not install is refused: the 400 lists every problem in `details.problems`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_automation_template_request** | [**CreateAutomationTemplateRequest**](CreateAutomationTemplateRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::CreateAutomationTemplate201Response**](createAutomationTemplate_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ai_provider_key

> models::DeleteAiProviderKey200Response delete_ai_provider_key(provider)
Remove an AI provider key

Removes your key for one provider; AI steps go back to Zernio's. Succeeds when no key was set. In a workspace this removes the workspace's key, which only its owner or an admin may do.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**provider** | **String** |  | [required] |

### Return type

[**models::DeleteAiProviderKey200Response**](deleteAiProviderKey_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_automation

> models::UpdateYoutubeDefaultPlaylist200Response delete_automation(automation_id)
Delete an automation

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |

### Return type

[**models::UpdateYoutubeDefaultPlaylist200Response**](updateYoutubeDefaultPlaylist_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_automation_template

> models::DeleteAutomationTemplate200Response delete_automation_template(template_id)
Delete an automation template

Deletes one of your team's templates and its share link. Automations already installed from it stay. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_id** | **String** | The template's id. | [required] |

### Return type

[**models::DeleteAutomationTemplate200Response**](deleteAutomationTemplate_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_automation

> models::CreateAutomation201Response get_automation(automation_id)
Get an automation

An automation installed from a template also carries `template`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |

### Return type

[**models::CreateAutomation201Response**](createAutomation_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_automation_approval

> models::GetAutomationApproval200Response get_automation_approval(automation_id, approval_id)
Get an approval request

One approval request with the changes it holds, who may decide it and whether you can.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**approval_id** | **String** |  | [required] |

### Return type

[**models::GetAutomationApproval200Response**](getAutomationApproval_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_automation_catalog

> models::GetAutomationCatalog200Response get_automation_catalog()
Get the automations catalog

What an automation can contain and where each part works, built from the same checks that validate a save, so it never offers what saving refuses.  - `schema`: the JSON Schema of the body of `POST /v1/automations`. - `triggers`: every trigger, tagged with its `kind`, with the `label`, `description`, picker `group`, `resourceGroup` and allowed `steps` a trigger picker shows. Ad rule and scheduled triggers list their intervals; event triggers list each event with its facts. - The other sections describe ad rules: per subject (campaign, ad set, ad) its metrics and steps with the platforms that accept them, plus filters, groups, alerts, conditions, limits and approval. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetAutomationCatalog200Response**](getAutomationCatalog_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_automation_controls

> models::GetAutomationControls200Response get_automation_controls()
Get automation controls

The team's switch for every ad rule, and each ad account's own switch and daily raise limit. Boosting automations do not read them.  Every team member sees the same controls. `adAccounts` lists each ad account your automations use, plus any ad account that has controls set. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetAutomationControls200Response**](getAutomationControls_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_automation_run

> models::GetAutomationRun200Response get_automation_run(automation_id, run_id)
Get one run of an automation

The run with each step it took, where its store keeps them: a flow run's nodes, a comment to DM log's DM and public reply, an ad rule, event or scheduled check's actions. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**run_id** | **String** |  | [required] |

### Return type

[**models::GetAutomationRun200Response**](getAutomationRun_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_automation_template

> models::CreateAutomationTemplate201Response get_automation_template(template_id)
Get an automation template

Returns one of your team's templates, with its inputs and automations. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_id** | **String** | The template's id. | [required] |

### Return type

[**models::CreateAutomationTemplate201Response**](createAutomationTemplate_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_automation_test_sample

> models::GetAutomationTestSample200Response get_automation_test_sample(automation_id)
Get a sample test body for an automation

A body `POST /v1/automations/{automationId}/test` accepts for this automation: a comment with its first keyword, an inbound event its flow's trigger takes, its event's webhook payload with sample values, or the contact a sequence enrolled last. Kinds that read live data instead take no event. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |

### Return type

[**models::GetAutomationTestSample200Response**](getAutomationTestSample_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_shared_automation_template

> models::CreateAutomationTemplate201Response get_shared_automation_template(share_token)
Get a shared automation template

Returns a template shared by link, from any team. Who made it and its install counts in that team are left out, and `share` is null. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**share_token** | **String** | The token from the template's `share.token`. | [required] |

### Return type

[**models::CreateAutomationTemplate201Response**](createAutomationTemplate_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_zernio_automation_template

> models::CreateAutomationTemplate201Response get_zernio_automation_template(template_id)
Get a Zernio automation template

Returns one of Zernio's ready-made templates in the same shape as your own: an ad rule (like `stop_losers`), a comment to DM (`comment-keyword-dm`, `comment-keyword-dm-follow-gate`) or a sequence (`sequence-welcome-series`, `sequence-nurture`).  In an ad rule, each threshold and budget or bid amount is an input with the template's own value as its default, so an install can change it or leave it. A comment to DM or a sequence asks for a profile and one account of it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_id** | **String** | The id of one of Zernio's templates, for example `stop_losers`. | [required] |

### Return type

[**models::CreateAutomationTemplate201Response**](createAutomationTemplate_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## install_automation_template

> models::AutomationTemplateInstallResponse install_automation_template(template_id, automation_template_install_request, idempotency_key)
Install an automation template

Creates every automation in the template, with your values in place of its inputs. All or nothing: if one automation fails, the ones already created are removed. New automations stay paused unless `status` is `active`.  To install on many ad accounts at once, send `targets` (up to 50). Each target is its own install with its own `inputs`, which win over the shared `inputs`. A failed target leaves the others in place, and the response is 207. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_id** | **String** | The template's id. | [required] |
**automation_template_install_request** | [**AutomationTemplateInstallRequest**](AutomationTemplateInstallRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::AutomationTemplateInstallResponse**](AutomationTemplateInstallResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## install_shared_automation_template

> models::AutomationTemplateInstallResponse install_shared_automation_template(share_token, automation_template_install_request, idempotency_key)
Install a shared automation template

Installs a template shared by link into your account, the same way as your own templates.  To install on many ad accounts at once, send `targets` (up to 50). Each target is its own install with its own `inputs`, which win over the shared `inputs`. A failed target leaves the others in place, and the response is 207. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**share_token** | **String** | The token from the template's `share.token`. | [required] |
**automation_template_install_request** | [**AutomationTemplateInstallRequest**](AutomationTemplateInstallRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::AutomationTemplateInstallResponse**](AutomationTemplateInstallResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## install_zernio_automation_template

> models::AutomationTemplateInstallResponse install_zernio_automation_template(template_id, automation_template_install_request, idempotency_key)
Install a Zernio automation template

Installs one of Zernio's ready-made templates. Leave a value input out to keep the template's default.  To install on many ad accounts at once, send `targets` (up to 50). Each target is its own install with its own `inputs`, which win over the shared `inputs`. A failed target leaves the others in place, and the response is 207. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_id** | **String** | The id of one of Zernio's templates, for example `stop_losers`. | [required] |
**automation_template_install_request** | [**AutomationTemplateInstallRequest**](AutomationTemplateInstallRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::AutomationTemplateInstallResponse**](AutomationTemplateInstallResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ai_provider_keys

> models::ListAiProviderKeys200Response list_ai_provider_keys()
List AI provider keys

Which AI providers have a key of yours on file (bring your own key), used by the AI steps of automations and workflows. Keys are never returned, only whether each is set.  In a workspace the keys are the workspace's, and the answer also says whether members without a key of their own may use them (`workspaceFallback`) and whether the caller may change them (`canManage`). 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::ListAiProviderKeys200Response**](listAiProviderKeys_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_automation_actions

> models::ListAutomationActions200Response list_automation_actions(automation_id, account_id, r#type, from, to, limit, cursor)
List automation actions

Every change your ad rules made, newest first: what changed, the value before and after, and whether it was applied, skipped or failed. What event and scheduled automations did is in each one's checks. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | Option<**String**> |  |  |
**account_id** | Option<**String**> | Only actions on this ads connection. |  |
**r#type** | Option<**String**> | A change reads as the value it set, so budget changes filter as `ads.set_budget`. |  |
**from** | Option<**String**> |  |  |
**to** | Option<**String**> |  |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**cursor** | Option<**String**> | `nextCursor` from the previous page. |  |

### Return type

[**models::ListAutomationActions200Response**](listAutomationActions_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_automation_approvals

> models::ListAutomationApprovals200Response list_automation_approvals(automation_id, status, limit)
List an automation's approval requests

The requests an automation sent for a person's approval before acting, newest first. Each lists the changes it holds, who may decide it and until when.  Only automations that ask for approval have requests. Others return 409. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**status** | Option<**String**> | Only requests in this status. |  |
**limit** | Option<**i32**> | How many requests to return. There is no cursor; the newest come first. |  |[default to 20]

### Return type

[**models::ListAutomationApprovals200Response**](listAutomationApprovals_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_automation_checks

> models::ListAutomationChecks200Response list_automation_checks(automation_id, limit, cursor)
List an automation's checks

Each time the automation ran, newest first, with what matched and what it did. For an event automation, each check is one event that reached it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**limit** | Option<**i32**> |  |  |[default to 20]
**cursor** | Option<**String**> | `nextCursor` from the previous page. |  |

### Return type

[**models::ListAutomationChecks200Response**](listAutomationChecks_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_automation_runs

> models::ListAutomationRuns200Response list_automation_runs(automation_id, status, since, limit, cursor)
List an automation's runs

Every run of any kind of automation, newest first, in one shape. Flows read both their run stores, comment to DM reads its engine runs and its older trigger logs, and ad rules, event and scheduled automations list their checks that acted or tried to (`/checks` lists every check). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**status** | Option<**String**> |  |  |
**since** | Option<**String**> | Only runs started at or after this time. |  |
**limit** | Option<**i32**> |  |  |[default to 20]
**cursor** | Option<**String**> | `nextCursor` from the previous page. |  |

### Return type

[**models::ListAutomationRuns200Response**](listAutomationRuns_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_automation_templates

> models::ListAutomationTemplates200Response list_automation_templates(scope)
List automation templates

Lists your team's templates, newest first. Every team member sees the templates any member saved. A team keeps up to 200. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**scope** | Option<**String**> | Which templates to list. Only `team` today. |  |[default to team]

### Return type

[**models::ListAutomationTemplates200Response**](listAutomationTemplates_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_automations

> models::ListAutomations200Response list_automations(account_id, ad_account_id, q, kind, limit, cursor)
List automations

Lists the automations on the profiles your key can reach, newest first, across every kind: ad rules, event automations, scheduled automations, sequences, comment to DM and flows. One `cursor` pages them all.  Each kind is listed only for callers its own route lets read it; the others are left out, never an error:  - **Sequences and comment to DM** need inbox access and a key with the `messages` group, as `/v1/sequences` and `/v1/comment-automations` do. - **Flows** need inbox access and a full-access key, as `/v1/workflows` does. - **Ad rules, event and scheduled automations** need only access to their profile, as reading, pausing and deleting them does. Creating, editing, activating or previewing an ad rule needs ads access. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | Option<**String**> | Only automations on this account: the ads connection of an ad rule, one of the `accountIds` of an event or scheduled automation, or the account a sequence, comment to DM or flow runs on. |  |
**ad_account_id** | Option<**String**> | Only ad rules checking this platform ad account. |  |
**q** | Option<**String**> | Only automations whose name contains this text, ignoring case. `%` and `_` match themselves. |  |
**kind** | Option<**String**> | Only these kinds, comma separated: `ad_rule`, `event`, `scheduled`, `sequence`, `comment`, `workflow`. |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**cursor** | Option<**String**> | `nextCursor` from the previous page, sent back unchanged with the same `q`, `kind`, `accountId` and `adAccountId`.  Opaque: it holds the creation time and id of the page's last automation, and the next page is every kind's automations strictly older than it, so an automation created meanwhile never shifts or repeats a page.  |  |

### Return type

[**models::ListAutomations200Response**](listAutomations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pause_automation

> models::CreateAutomation201Response pause_automation(automation_id)
Turn an automation off

Pausing never needs ads access.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |

### Return type

[**models::CreateAutomation201Response**](createAutomation_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## preview_automation

> models::AutomationPreview preview_automation(automation_id, limit)
Preview a saved automation

Shows what an ad rule would do if it ran now. Nothing is changed. Event and scheduled automations cannot be previewed yet (400, `not_supported`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**limit** | Option<**i32**> | How many subjects to list, matches first. `evaluated` and `matched` always count them all. |  |[default to 100]

### Return type

[**models::AutomationPreview**](AutomationPreview.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## preview_automation_draft

> models::AutomationPreview preview_automation_draft(create_automation_request, limit)
Preview an unsaved automation

Shows what an ad rule would do if it ran now, without saving it or changing anything: every object it checks, each condition with its actual value, and the steps a match would run. It refuses what saving would refuse.  Event and scheduled automations cannot be previewed yet (400, `not_supported`).  The draft can instead be sent as `name` and an automation `graph` (`AutomationGraph`), previewed exactly as its own shape would be. A comment to DM or flow graph is refused (`not_supported`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_automation_request** | [**CreateAutomationRequest**](CreateAutomationRequest.md) |  | [required] |
**limit** | Option<**i32**> | How many subjects to list, matches first. `evaluated` and `matched` always count them all. |  |[default to 100]

### Return type

[**models::AutomationPreview**](AutomationPreview.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## reject_automation_approval

> models::GetAutomationApproval200Response reject_automation_approval(automation_id, approval_id, automation_approval_decision)
Reject an approval request

Rejects a pending request: every change it holds is skipped and nothing is changed on the ad account.  Only the approvers the automation names now can decide, matched by the email of the user behind the API key. Rejecting needs no ads access, like pausing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**approval_id** | **String** |  | [required] |
**automation_approval_decision** | Option<[**AutomationApprovalDecision**](AutomationApprovalDecision.md)> |  |  |

### Return type

[**models::GetAutomationApproval200Response**](getAutomationApproval_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## set_ai_provider_key

> models::SetAiProviderKey200Response set_ai_provider_key(provider, set_ai_provider_key_request)
Set an AI provider key

Stores your key for one provider, encrypted. AI steps of automations and workflows then run on it instead of Zernio's. Replaces any key already set. The key is checked only for its format, not against the provider, and is never returned.  In a workspace this sets the workspace's key, which only its owner or an admin may do. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**provider** | **String** |  | [required] |
**set_ai_provider_key_request** | [**SetAiProviderKeyRequest**](SetAiProviderKeyRequest.md) |  | [required] |

### Return type

[**models::SetAiProviderKey200Response**](setAiProviderKey_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## take_over_automation

> models::TakeOverAutomation200Response take_over_automation(automation_id)
Take over an automation

Makes the caller the automation's owner, so its AI steps use the caller's own AI key. Only the owner or an admin of the active workspace can take over, from the dashboard.  When the member who made an automation leaves the workspace, its AI steps pause until it is taken over; every other step keeps running. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |

### Return type

[**models::TakeOverAutomation200Response**](takeOverAutomation_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## test_automation

> models::TestAutomation200Response test_automation(automation_id, test_automation_request)
Test an automation on a sample event

Runs one sample through the automation's own decision code and says whether it would run, what it matched and the steps it would take. Nothing is claimed, sent or written, whatever the automation does.  What each kind reads:  - Comment to DM: a comment (`event.text`, `event.platformPostId`). - Flow: an inbound event (`event.trigger`, `event.text`, `event.firstMessage`). - Event automation: the event's webhook payload, or the sample payload when `event` is left out. - Ad rule: the ad account as it is now, like a preview. `subjectId` narrows to one object. - Scheduled automation: the posts it would check now, and its next check. `subjectId` narrows to one post. - Sequence: the contact in `subjectId`.  A paused or draft automation is tested as if it were live, and answers `wouldRun: false` with its status as `reason`. Cooldowns, daily caps and a conversation's live run read history and are left out. `GET /v1/automations/{automationId}/test/sample` returns a body to start from. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**test_automation_request** | Option<[**TestAutomationRequest**](TestAutomationRequest.md)> |  |  |

### Return type

[**models::TestAutomation200Response**](testAutomation_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ai_provider_fallback

> models::UpdateAiProviderFallback200Response update_ai_provider_fallback(update_ai_provider_fallback_request)
Let members use the workspace's AI keys

Turns `workspaceFallback` on or off. Workspaces only (409 elsewhere); only the workspace owner or an admin may call it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_ai_provider_fallback_request** | [**UpdateAiProviderFallbackRequest**](UpdateAiProviderFallbackRequest.md) |  | [required] |

### Return type

[**models::UpdateAiProviderFallback200Response**](updateAiProviderFallback_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_automation

> models::CreateAutomation201Response update_automation(automation_id, update_automation_request, if_match)
Edit an automation

Replaces the top-level fields you send and keeps the rest: to change one step, send all of `steps`. The result is checked as a whole automation, so problems carry the same paths as on create.  An automation keeps its kind, and an ad rule stays on its ad account. Send `alert: null` to remove an ad rule's alert.  Send the `version` you read as `If-Match`: if the automation was saved since, the edit is refused with a 409 (`automation_stale`). An edit is also refused with a 409 when another save lands while it is being applied.  An edit to a flow or a comment to DM automation also applies to runs already in progress: their next step uses the saved version. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**automation_id** | **String** |  | [required] |
**update_automation_request** | [**UpdateAutomationRequest**](UpdateAutomationRequest.md) |  | [required] |
**if_match** | Option<**String**> | The automation's `version` when you read it. |  |

### Return type

[**models::CreateAutomation201Response**](createAutomation_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_automation_ad_account_controls

> models::GetAutomationControls200Response update_automation_ad_account_controls(update_automation_ad_account_controls_request)
Update one ad account's controls

Turns ad rules off or on for one ad account, sets its daily raise limit, or both. Send at least one of `paused` and `dailyRaiseLimit`; fields you leave out keep their value.  The ad account must be one the connection in `accountId` reaches, as for an automation on it. Controls apply to every ad rule of the team on that ad account. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_automation_ad_account_controls_request** | [**UpdateAutomationAdAccountControlsRequest**](UpdateAutomationAdAccountControlsRequest.md) |  | [required] |

### Return type

[**models::GetAutomationControls200Response**](getAutomationControls_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_automation_controls

> models::GetAutomationControls200Response update_automation_controls(update_automation_controls_request)
Turn every ad automation off or on

Turns every ad rule of the team off (`paused: true`) or back on. Each rule keeps its own status, so turning the switch back on resumes exactly the rules that were active.  Scheduled automations that boost posts are not stopped by it: pause them one by one.  It reaches every profile, so only the account owner or a full-access team member can use it. A key limited to some profiles gets 403.  Turning off a switch that is already off keeps its original `pausedAt`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_automation_controls_request** | [**UpdateAutomationControlsRequest**](UpdateAutomationControlsRequest.md) |  | [required] |

### Return type

[**models::GetAutomationControls200Response**](getAutomationControls_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_automation_template

> models::CreateAutomationTemplate201Response update_automation_template(template_id, update_automation_template_request)
Update an automation template

Renames a template, turns its share link on or off, or replaces its automations. Send at least one field.  Renaming or sharing keeps the `version`. New content (`from` or `automations`) is a new version; automations already installed keep the version they came from.  `visibility: link` turns the share link on (the same link while it stays on) and `visibility: team` revokes it. To copy a shared template, use `POST /v1/automations/templates` instead. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_id** | **String** | The template's id. | [required] |
**update_automation_template_request** | [**UpdateAutomationTemplateRequest**](UpdateAutomationTemplateRequest.md) |  | [required] |

### Return type

[**models::CreateAutomationTemplate201Response**](createAutomationTemplate_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

