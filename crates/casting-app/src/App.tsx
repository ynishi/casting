import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";

interface ToolConfig {
  tool_name: string;
  persona?: string;
  aliases?: string[];
  created_at: string;
}

interface Message {
  role: "user" | "assistant";
  content: string;
}

function App() {
  const [toolConfig, setToolConfig] = useState<ToolConfig | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [messages, setMessages] = useState<Message[]>([]);
  const [input, setInput] = useState("");
  const [isLoading, setIsLoading] = useState(false);
  const messagesEndRef = useRef<HTMLDivElement>(null);

  // Get tool name from command line args (we'll implement this later)
  // For now, hardcode to "kanri" for testing
  const toolName = "kanri";

  useEffect(() => {
    console.log("🔍 Starting initialization...");

    // Load tool configuration and initialize session
    invoke<ToolConfig>("get_tool_config", { toolName })
      .then((config) => {
        console.log("✅ Tool config loaded:", config);
        setToolConfig(config);
        return invoke("init_claude_session", { toolName });
      })
      .then(() => {
        console.log("✅ Claude session initialized");
      })
      .catch((err) => {
        console.error("❌ Error:", err);
        setError(String(err));
      });
  }, [toolName]);

  // Auto-scroll to bottom
  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages]);

  const handleSend = async () => {
    if (!input.trim() || isLoading) return;

    const userMessage = input.trim();
    setInput("");
    setMessages((prev) => [...prev, { role: "user", content: userMessage }]);
    setIsLoading(true);

    try {
      console.log("📤 Sending to Claude:", userMessage);
      const response = await invoke<string>("send_message", { message: userMessage });
      console.log("✅ Got response:", response);

      setMessages((prev) => [...prev, { role: "assistant", content: response }]);
    } catch (err) {
      console.error("❌ Error:", err);
      setMessages((prev) => [
        ...prev,
        { role: "assistant", content: `Error: ${err}` },
      ]);
    } finally {
      setIsLoading(false);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  if (error) {
    return (
      <div className="flex items-center justify-center h-full bg-gray-50">
        <div className="text-center">
          <h1 className="text-xl font-semibold text-red-600">Error</h1>
          <p className="text-gray-600 mt-2">{error}</p>
        </div>
      </div>
    );
  }

  if (!toolConfig) {
    return (
      <div className="flex items-center justify-center h-full bg-gray-50">
        <p className="text-gray-400">Loading...</p>
      </div>
    );
  }

  return (
    <div className="flex flex-col h-full bg-gray-50">
      {/* Header */}
      <div className="bg-white border-b border-gray-200 px-4 py-3">
        <h1 className="text-lg font-semibold text-gray-800">
          Casting - {toolConfig.tool_name}
        </h1>
        {toolConfig.persona && (
          <p className="text-sm text-gray-500">{toolConfig.persona}</p>
        )}
      </div>

      {/* Messages */}
      <div className="flex-1 overflow-y-auto px-4 py-4">
        {messages.length === 0 ? (
          <div className="flex items-center justify-center h-full text-gray-400">
            <p>日本語入力OK！変換を確認しながらタイプできます</p>
          </div>
        ) : (
          <div className="space-y-4">
            {messages.map((msg, idx) => (
              <div
                key={idx}
                className={`flex ${msg.role === "user" ? "justify-end" : "justify-start"}`}
              >
                <div
                  className={`max-w-[80%] rounded-lg px-4 py-2 ${
                    msg.role === "user"
                      ? "bg-blue-500 text-white"
                      : "bg-white border border-gray-200 text-gray-800"
                  }`}
                >
                  <pre className="whitespace-pre-wrap font-sans">{msg.content}</pre>
                </div>
              </div>
            ))}
            <div ref={messagesEndRef} />
          </div>
        )}
      </div>

      {/* Input Area */}
      <div className="bg-white border-t border-gray-200 px-4 py-3">
        <div className="flex gap-2">
          <textarea
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="メッセージを入力... (Enter: 送信, Shift+Enter: 改行)"
            disabled={isLoading}
            className="flex-1 px-3 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500 resize-none disabled:bg-gray-100"
            rows={3}
          />
          <button
            onClick={handleSend}
            disabled={isLoading || !input.trim()}
            className="px-6 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 focus:outline-none focus:ring-2 focus:ring-blue-500 disabled:bg-gray-300 disabled:cursor-not-allowed self-end"
          >
            {isLoading ? "送信中..." : "送信"}
          </button>
        </div>
        <p className="text-xs text-gray-500 mt-2">
          💡 日本語変換を確認しながら入力できます
        </p>
      </div>
    </div>
  );
}

export default App;
