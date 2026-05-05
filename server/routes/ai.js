import express from 'express'
import { query, queryOne, execute } from '../db.js'
import { getDefaultAiModel, getProviderConfig } from '../ai-utils.js'
import { scrapeWebpage, convertToMarkdown, scrapeWithPlaywright, scrapeWebpageAuto } from '../utils/web-scraper.js'

const router = express.Router()

const getContextData = async () => {
  const websites = await query('SELECT id, name, alias, url, description FROM websites ORDER BY created_at DESC')
  const passwords = await query(`
    SELECT id, title, username, website_url, website_name, notes 
    FROM passwords 
    ORDER BY created_at DESC
  `)
  const snippets = await query('SELECT id, title, language, description, tags FROM code_snippets ORDER BY created_at DESC')
  
  return { websites, passwords, snippets }
}

const buildSystemPrompt = (contextData, aiModelInfo) => {
  let prompt = `你是一个智能助手，可以访问用户的数据。以下是用户的数据上下文：

## 网站管理数据：
${contextData.websites.length > 0 
  ? contextData.websites.map(w => `- ${w.name}${w.alias ? ` (${w.alias})` : ''}: ${w.url}${w.description ? ` - ${w.description}` : ''}`).join('\n')
  : '暂无网站数据'}

## 密码管理数据：
${contextData.passwords.length > 0 
  ? contextData.passwords.map(p => `- ${p.title || p.website_name || '未命名'}: 账号 ${p.username}${p.website_url ? `, URL: ${p.website_url}` : ''}`).join('\n')
  : '暂无密码数据'}
注意：出于安全考虑，不要在回复中显示实际密码内容。

## 代码片段数据：
${contextData.snippets.length > 0 
  ? contextData.snippets.map(s => `- ${s.title} (${s.language})${s.description ? `: ${s.description}` : ''}${s.tags ? ` [${Array.isArray(s.tags) ? s.tags.join(', ') : s.tags}]` : ''}`).join('\n')
  : '暂无代码片段数据'}

## 当前 AI 模型：
- 提供商: ${aiModelInfo?.provider || '未设置'}
- 模型: ${aiModelInfo?.model || '未设置'}

请根据这些数据回答用户的问题。如果用户询问相关内容，你可以引用具体的数据项。回复时请使用中文。`

  return prompt
}

const findReferences = (contextData, queryText) => {
  const references = []
  const lowerQuery = queryText.toLowerCase()
  
  contextData.websites.forEach(w => {
    if (lowerQuery.includes(w.name?.toLowerCase()) || 
        (w.alias && lowerQuery.includes(w.alias.toLowerCase())) ||
        lowerQuery.includes(w.url?.toLowerCase())) {
      references.push({ type: '网站', id: w.id, name: w.name })
    }
  })
  
  contextData.passwords.forEach(p => {
    const name = p.title || p.website_name
    if (name && lowerQuery.includes(name.toLowerCase()) ||
        lowerQuery.includes(p.username?.toLowerCase())) {
      references.push({ type: '密码', id: p.id, name: name || p.username })
    }
  })
  
  contextData.snippets.forEach(s => {
    if (lowerQuery.includes(s.title?.toLowerCase()) ||
        lowerQuery.includes(s.language?.toLowerCase())) {
      references.push({ type: '代码', id: s.id, name: s.title })
    }
  })
  
  return references.slice(0, 5)
}

const fetchWithTimeout = async (url, options, timeout = 120000) => {
  const controller = new AbortController()
  const timeoutId = setTimeout(() => controller.abort(), timeout)
  
  try {
    const response = await fetch(url, {
      ...options,
      signal: controller.signal
    })
    clearTimeout(timeoutId)
    return response
  } catch (error) {
    clearTimeout(timeoutId)
    if (error.name === 'AbortError') {
      throw new Error('请求超时，请检查网络连接或尝试使用其他 AI 服务')
    }
    throw error
  }
}

const buildMessageContent = (text, images = []) => {
  if (!images || images.length === 0) {
    return text
  }
  
  const content = []
  
  if (text) {
    content.push({ type: 'text', text })
  }
  
  images.forEach(img => {
    content.push({
      type: 'image_url',
      image_url: {
        url: img.url || img
      }
    })
  })
  
  return content
}

router.post('/chat', async (req, res) => {
  const { message: userMessage, history = [], stream = true, systemPrompt: customSystemPrompt, continueFrom = null, temperature = 0.7, max_tokens = 4096, images = [] } = req.body
  
  if (!userMessage && !continueFrom && images.length === 0) {
    return res.status(400).json({ error: '消息不能为空' })
  }
  
  try {
    const aiModel = await getDefaultAiModel()
    
    if (!aiModel) {
      return res.status(400).json({ error: '请先在设置中配置 AI 模型' })
    }
    
    const { provider, api_key, base_url, model } = aiModel
    
    const contextData = await getContextData()
    const defaultSystemPrompt = buildSystemPrompt(contextData, aiModel)
    const systemPrompt = customSystemPrompt || defaultSystemPrompt
    const references = findReferences(contextData, userMessage || '')
    
    const config = getProviderConfig(provider, base_url, model)
    
    if (!config.url) {
      return res.status(400).json({ error: '请先在设置中配置 API Base URL' })
    }
    
    let messages
    if (continueFrom) {
      messages = [
        { role: 'system', content: systemPrompt },
        ...history.map(m => ({ role: m.role, content: m.content })),
        { role: 'user', content: `请继续输出以下内容的剩余部分（从上次中断的地方继续，不要重复已输出的内容）：

上次已输出的内容：
---
${continueFrom}
---

请继续输出剩余内容：` }
      ]
    } else {
      const userContent = buildMessageContent(userMessage, images)
      messages = [
        { role: 'system', content: systemPrompt },
        ...history.map(m => {
          if (m.images && m.images.length > 0) {
            return { role: m.role, content: buildMessageContent(m.content, m.images) }
          }
          return { role: m.role, content: m.content }
        }),
        { role: 'user', content: userContent }
      ]
    }
    
    if (stream && config.type !== 'anthropic') {
      res.setHeader('Content-Type', 'text/event-stream')
      res.setHeader('Cache-Control', 'no-cache')
      res.setHeader('Connection', 'keep-alive')
      
      const openaiRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${api_key}`
        },
        body: JSON.stringify({
          model: config.model,
          messages: messages,
          max_tokens: max_tokens,
          temperature: temperature,
          stream: true
        })
      }, 300000)
      
      if (!openaiRes.ok) {
        const errorData = await openaiRes.json().catch(() => ({}))
        res.write(`data: ${JSON.stringify({ error: errorData.error?.message || `API 错误 (${openaiRes.status})` })}\n\n`)
        res.end()
        return
      }
      
      const reader = openaiRes.body.getReader()
      const decoder = new TextDecoder()
      
      try {
        while (true) {
          const { done, value } = await reader.read()
          if (done) break
          
          const chunk = decoder.decode(value, { stream: true })
          const lines = chunk.split('\n').filter(line => line.trim() !== '')
          
          for (const line of lines) {
            if (line.startsWith('data: ')) {
              const data = line.slice(6)
              if (data === '[DONE]') {
                res.write(`data: ${JSON.stringify({ done: true, references })}\n\n`)
              } else {
                try {
                  const parsed = JSON.parse(data)
                  const content = parsed.choices?.[0]?.delta?.content
                  if (content) {
                    res.write(`data: ${JSON.stringify({ content })}\n\n`)
                  }
                  if (parsed.choices?.[0]?.finish_reason === 'length') {
                    res.write(`data: ${JSON.stringify({ truncated: true })}\n\n`)
                  }
                } catch (e) {
                  // ignore parse errors
                }
              }
            }
          }
        }
      } catch (readError) {
        console.error('Stream read error:', readError)
      }
      
      res.end()
      return
    }
    
    let response
    
    if (config.type === 'anthropic') {
      const anthropicRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'x-api-key': api_key,
          'anthropic-version': '2023-06-01'
        },
        body: JSON.stringify({
          model: config.model,
          max_tokens: max_tokens,
          messages: messages.filter(m => m.role !== 'system').map(m => ({
            role: m.role,
            content: m.content
          })),
          system: systemPrompt
        })
      })
      
      if (!anthropicRes.ok) {
        const errorData = await anthropicRes.json().catch(() => ({}))
        throw new Error(errorData.error?.message || `API 错误 (${anthropicRes.status}): 请检查 API Key 和配置`)
      }
      
      const data = await anthropicRes.json()
      response = {
        content: data.content?.[0]?.text || '抱歉，无法获取回复。',
        references
      }
    } else {
      const openaiRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${api_key}`
        },
        body: JSON.stringify({
          model: config.model,
          messages: messages,
          max_tokens: max_tokens,
          temperature: temperature
        })
      })
      
      if (!openaiRes.ok) {
        const errorData = await openaiRes.json().catch(() => ({}))
        const errorMsg = errorData.error?.message || `API 错误 (${openaiRes.status})`
        if (openaiRes.status === 404) {
          throw new Error('API 地址不正确或模型不存在，请检查设置中的 API Base URL 和模型名称')
        }
        throw new Error(errorMsg)
      }
      
      const data = await openaiRes.json()
      response = {
        content: data.choices?.[0]?.message?.content || '抱歉，无法获取回复。',
        references
      }
    }
    
    res.json({ data: response })
  } catch (error) {
    console.error('AI Chat Error:', error)
    let errorMessage = error.message || 'AI 对话失败'
    if (error.cause?.code === 'UND_ERR_CONNECT_TIMEOUT') {
      errorMessage = '连接超时，请检查网络或尝试使用国内代理地址'
    }
    res.status(500).json({ error: errorMessage })
  }
})

router.get('/context', async (req, res) => {
  try {
    const contextData = await getContextData()
    res.json({ data: contextData })
  } catch (error) {
    res.status(500).json({ error: error.message })
  }
})

router.post('/format-document', async (req, res) => {
  const { content, title, stream = true } = req.body
  
  if (!content) {
    return res.status(400).json({ error: '文档内容不能为空' })
  }
  
  try {
    const aiModel = await getDefaultAiModel()
    
    if (!aiModel) {
      return res.status(400).json({ error: '请先在设置中配置 AI 模型' })
    }
    
    const { provider, api_key, base_url, model } = aiModel
    
    const config = getProviderConfig(provider, base_url, model)
    
    if (!config.url) {
      return res.status(400).json({ error: '请先在设置中配置 API Base URL' })
    }
    
    const systemPrompt = `你是文档格式整理助手。请按以下规则整理Markdown文档：

1. 标题层级清晰，前后有空行
2. 代码块用 \`\`\`语言名 包裹，自动检测语言
3. 列表格式正确，嵌套缩进一致
4. 段落间空行分隔，删除多余空行
5. 重要内容用**加粗**，引用用>
6. 表格用标准Markdown格式
7. 图片URL绝对不要修改，\`![](URL)\` 保持原样
8. \`__BASE64_IMAGE_N__\` 占位符必须保留

直接输出整理后的内容，不要解释。`

    const userMessage = `整理格式${title ? `（${title}）` : ''}：

${content}`

    const messages = [
      { role: 'system', content: systemPrompt },
      { role: 'user', content: userMessage }
    ]
    
    if (stream && config.type !== 'anthropic') {
      res.setHeader('Content-Type', 'text/event-stream')
      res.setHeader('Cache-Control', 'no-cache')
      res.setHeader('Connection', 'keep-alive')
      
      const openaiRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${api_key}`
        },
        body: JSON.stringify({
          model: config.model,
          messages: messages,
          max_tokens: 16384,
          stream: true
        })
      }, 300000)
      
      if (!openaiRes.ok) {
        const errorData = await openaiRes.json().catch(() => ({}))
        res.write(`data: ${JSON.stringify({ error: errorData.error?.message || `API 错误 (${openaiRes.status})` })}\n\n`)
        res.end()
        return
      }
      
      const reader = openaiRes.body.getReader()
      const decoder = new TextDecoder()
      
      try {
        while (true) {
          const { done, value } = await reader.read()
          if (done) break
          
          const chunk = decoder.decode(value, { stream: true })
          const lines = chunk.split('\n').filter(line => line.trim() !== '')
          
          for (const line of lines) {
            if (line.startsWith('data: ')) {
              const data = line.slice(6)
              if (data === '[DONE]') {
                res.write(`data: ${JSON.stringify({ done: true })}\n\n`)
              } else {
                try {
                  const parsed = JSON.parse(data)
                  const content = parsed.choices?.[0]?.delta?.content
                  if (content) {
                    res.write(`data: ${JSON.stringify({ content })}\n\n`)
                  }
                } catch (e) {
                  // ignore parse errors
                }
              }
            }
          }
        }
      } catch (readError) {
        console.error('Stream read error:', readError)
      }
      
      res.end()
      return
    }
    
    let formattedContent
    
    if (config.type === 'anthropic') {
      const anthropicRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'x-api-key': api_key,
          'anthropic-version': '2023-06-01'
        },
        body: JSON.stringify({
          model: config.model,
          max_tokens: 16384,
          messages: [{ role: 'user', content: userMessage }],
          system: systemPrompt
        })
      })
      
      if (!anthropicRes.ok) {
        const errorData = await anthropicRes.json().catch(() => ({}))
        throw new Error(errorData.error?.message || `API 错误 (${anthropicRes.status})`)
      }
      
      const data = await anthropicRes.json()
      formattedContent = data.content?.[0]?.text || content
    } else {
      const openaiRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${api_key}`
        },
        body: JSON.stringify({
          model: config.model,
          messages: messages,
          max_tokens: 16384
        })
      })
      
      if (!openaiRes.ok) {
        const errorData = await openaiRes.json().catch(() => ({}))
        throw new Error(errorData.error?.message || `API 错误 (${openaiRes.status})`)
      }
      
      const data = await openaiRes.json()
      formattedContent = data.choices?.[0]?.message?.content || content
    }
    
    res.json({ data: { content: formattedContent } })
  } catch (error) {
    console.error('Format Document Error:', error)
    res.status(500).json({ error: error.message || '文档整理失败' })
  }
})

router.post('/import-url', async (req, res) => {
  const { url, stream = true, continueFrom = null, usePlaywright = false, preferPlaywright = false } = req.body
  
  if (!url) {
    return res.status(400).json({ error: 'URL不能为空' })
  }
  
  try {
    const aiModel = await getDefaultAiModel()
    
    if (!aiModel) {
      return res.status(400).json({ error: '请先在设置中配置 AI 模型' })
    }
    
    const { provider, api_key, base_url, model } = aiModel
    
    const config = getProviderConfig(provider, base_url, model)
    
    if (!config.url) {
      return res.status(400).json({ error: '请先在设置中配置 API Base URL' })
    }
    
    let webpageContent = ''
    let webpageTitle = ''
    
    if (!continueFrom) {
      try {
        let scrapedData
        
        if (usePlaywright) {
          scrapedData = await scrapeWithPlaywright(url, {
            timeout: 90000,
            downloadImages: true,
            maxImages: 100,
            waitTime: 1500
          })
        } else if (preferPlaywright) {
          scrapedData = await scrapeWebpageAuto(url, {
            timeout: 60000,
            downloadImages: true,
            maxImages: 20,
            preferPlaywright: true
          })
        } else {
          scrapedData = await scrapeWebpage(url, {
            timeout: 30000,
            downloadImages: true,
            maxImages: 20
          })
        }
        
        webpageTitle = scrapedData.title
        webpageContent = convertToMarkdown(scrapedData)
        
        webpageContent = webpageContent
          .replace(/\n{3,}/g, '\n\n')
          .replace(/[ \t]+/g, ' ')
          .trim()
      } catch (fetchError) {
        return res.status(400).json({ error: `无法获取网页内容: ${fetchError.message}` })
      }
      
      if (!webpageContent) {
        return res.status(400).json({ error: '网页内容为空' })
      }
    }
    
    const systemPrompt = `你是内容整理助手，将网页转为Markdown文档。

规则：
1. 提取合适的一级标题
2. 必须删除：导航、logo、作者、时间、阅读数、点赞、评论、备案号、推荐文章、广告、版权声明、分享按钮
3. 保留正文、核心观点、代码示例
4. 代码用 \`\`\`语言名 包裹
5. 链接用 [文字](URL)
6. 图片用 ![](URL)，图片URL不要修改
7. 表格用标准格式

直接输出Markdown，不解释。`

    let userMessage
    if (continueFrom) {
      userMessage = `继续输出（从中断处继续，不重复）：

${continueFrom}
---

继续：`
    } else {
      userMessage = `转换以下网页为Markdown${webpageTitle ? `（${webpageTitle}）` : ''}：

${webpageContent}`
    }

    const messages = [
      { role: 'system', content: systemPrompt },
      { role: 'user', content: userMessage }
    ]
    
    if (stream && config.type !== 'anthropic') {
      res.setHeader('Content-Type', 'text/event-stream')
      res.setHeader('Cache-Control', 'no-cache')
      res.setHeader('Connection', 'keep-alive')
      
      const openaiRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${api_key}`
        },
        body: JSON.stringify({
          model: config.model,
          messages: messages,
          max_tokens: 16384,
          stream: true
        })
      }, 600000)
      
      if (!openaiRes.ok) {
        const errorData = await openaiRes.json().catch(() => ({}))
        res.write(`data: ${JSON.stringify({ error: errorData.error?.message || `API 错误 (${openaiRes.status})` })}\n\n`)
        res.end()
        return
      }
      
      const reader = openaiRes.body.getReader()
      const decoder = new TextDecoder()
      
      try {
        while (true) {
          const { done, value } = await reader.read()
          if (done) break
          
          const chunk = decoder.decode(value, { stream: true })
          const lines = chunk.split('\n').filter(line => line.trim() !== '')
          
          for (const line of lines) {
            if (line.startsWith('data: ')) {
              const data = line.slice(6)
              if (data === '[DONE]') {
                res.write(`data: ${JSON.stringify({ done: true })}\n\n`)
              } else {
                try {
                  const parsed = JSON.parse(data)
                  const content = parsed.choices?.[0]?.delta?.content
                  if (content) {
                    res.write(`data: ${JSON.stringify({ content })}\n\n`)
                  }
                  if (parsed.choices?.[0]?.finish_reason === 'length') {
                    res.write(`data: ${JSON.stringify({ truncated: true })}\n\n`)
                  }
                } catch (e) {
                  // ignore parse errors
                }
              }
            }
          }
        }
      } catch (readError) {
        console.error('Stream read error:', readError)
      }
      
      res.end()
      return
    }
    
    let formattedContent
    
    if (config.type === 'anthropic') {
      const anthropicRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'x-api-key': api_key,
          'anthropic-version': '2023-06-01'
        },
        body: JSON.stringify({
          model: config.model,
          max_tokens: 16384,
          messages: [{ role: 'user', content: userMessage }],
          system: systemPrompt
        })
      })
      
      if (!anthropicRes.ok) {
        const errorData = await anthropicRes.json().catch(() => ({}))
        throw new Error(errorData.error?.message || `API 错误 (${anthropicRes.status})`)
      }
      
      const data = await anthropicRes.json()
      formattedContent = data.content?.[0]?.text || ''
    } else {
      const openaiRes = await fetchWithTimeout(config.url, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${api_key}`
        },
        body: JSON.stringify({
          model: config.model,
          messages: messages,
          max_tokens: 16384
        })
      })
      
      if (!openaiRes.ok) {
        const errorData = await openaiRes.json().catch(() => ({}))
        throw new Error(errorData.error?.message || `API 错误 (${openaiRes.status})`)
      }
      
      const data = await openaiRes.json()
      formattedContent = data.choices?.[0]?.message?.content || ''
    }
    
    res.json({ data: { content: formattedContent, title: webpageTitle } })
  } catch (error) {
    console.error('Import URL Error:', error)
    res.status(500).json({ error: error.message || '导入网页失败' })
  }
})

export default router
