# EventAgent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **Name** | The assistant or agent product. `other` for anything else, named in `vendor`. (enum: chatgpt, claude, perplexity, gemini, copilot, meta_ai, grok, deepseek, other) | 
**vendor** | Option<**String**> | The company or product as you know it, e.g. openai, anthropic, Comet. | [optional]
**protocol** | Option<**Protocol**> | How the agent reached you: Agentic Commerce Protocol (acp), Universal Commerce Protocol (ucp), a Shopify AI channel order (shopify_agentic), Copilot Checkout, Perplexity buying, an MCP tool call, a business messaging agent, or an agent driving a browser on your site. (enum: acp, ucp, shopify_agentic, copilot_checkout, perplexity_buy, mcp, business_agent, browser) | [optional]
**involvement** | Option<**Involvement**> | Defaults to executed when `protocol` is given, else referred. (enum: executed, referred) | [optional]
**verified** | Option<**bool**> | Set only by Zernio, after checking a Web Bot Auth or Visa Trusted Agent Protocol signature. A value sent through the API is stored as false. | [optional]
**verification_method** | Option<**VerificationMethod**> |  (enum: web_bot_auth, visa_tap, user_agent, declared) | [optional]
**session_id** | Option<**String**> | The agent's session, checkout or conversation id. | [optional]
**run_id** | Option<**String**> | The agent's run id, when it has one apart from the session. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


