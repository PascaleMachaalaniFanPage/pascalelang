import React, { useState } from 'react';
import { PLAYGROUND_TARGETS, PASLANG_SOURCE_CODE, PlaygroundTarget } from '../data/playgroundCodes';
import { Terminal, Copy, Check } from 'lucide-react';

export const InteractiveEditor: React.FC = () => {
  const [selectedTargetId, setSelectedTargetId] = useState<string>('python');
  const [copiedTarget, setCopiedTarget] = useState<boolean>(false);
  const [copiedPaslang, setCopiedPaslang] = useState<boolean>(false);

  const currentTarget: PlaygroundTarget = PLAYGROUND_TARGETS.find(t => t.id === selectedTargetId) || PLAYGROUND_TARGETS[0];

  const handleCopyTarget = () => {
    navigator.clipboard.writeText(currentTarget.code);
    setCopiedTarget(true);
    setTimeout(() => setCopiedTarget(false), 2000);
  };

  const handleCopyPaslang = () => {
    navigator.clipboard.writeText(PASLANG_SOURCE_CODE);
    setCopiedPaslang(true);
    setTimeout(() => setCopiedPaslang(false), 2000);
  };

  return (
    <section className="relative py-20 sm:py-28 border-t border-white/5" id="playground">
      {/* Background radial glow */}
      <div className="absolute top-1/3 right-1/4 w-96 h-96 bg-purple-600/15 rounded-full blur-3xl pointer-events-none -z-10" />

      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        {/* Section Title */}
        <div className="text-center max-w-3xl mx-auto space-y-4 mb-14">
          <div className="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full bg-pink-500/10 border border-pink-500/20 text-pink-300 text-xs sm:text-sm font-semibold">
            <Terminal className="w-3.5 h-3.5" />
            <span>شاهد الكود قيد العمل فورياً</span>
          </div>
          <h2 className="text-3xl sm:text-4xl lg:text-5xl font-black tracking-tight text-white">
            مترجم الأناقة التفاعلي المباشر
          </h2>
          <p className="text-base sm:text-lg text-slate-300 leading-relaxed font-light">
            قارن بين كود <strong className="text-amber-300 font-semibold font-mono">.paslang</strong> الموسيقي وناتج الترجمة المباشر إلى لغات البرمجة العالمية، مع الحفاظ على المنطق الدقيق ومعالجة الأخطاء.
          </p>
        </div>

        {/* Editor Wrapper Grid */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8 items-stretch">
          
          {/* Left Side: Pascalelang Source Code */}
          <div className="flex flex-col rounded-3xl bg-slate-950 border border-white/10 overflow-hidden shadow-2xl">
            
            {/* Header */}
            <div className="px-5 py-4 bg-slate-900/90 border-b border-white/10 flex items-center justify-between">
              <div className="flex items-center gap-3">
                <div className="flex items-center gap-1.5">
                  <div className="w-3 h-3 rounded-full bg-rose-500/80" />
                  <div className="w-3 h-3 rounded-full bg-amber-500/80" />
                  <div className="w-3 h-3 rounded-full bg-emerald-500/80" />
                </div>
                <span className="font-mono text-xs sm:text-sm text-slate-300 font-medium mr-2">
                  program.paslang
                </span>
              </div>

              <div className="flex items-center gap-2">
                <span className="text-[11px] font-mono px-2.5 py-1 rounded-md bg-fuchsia-500/15 text-fuchsia-300 border border-fuchsia-500/25">
                  Pascalelang Source
                </span>
                <button
                  onClick={handleCopyPaslang}
                  className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 text-slate-300 hover:text-white transition-colors cursor-pointer"
                  title="نسخ كود باسكاليلانغ"
                >
                  {copiedPaslang ? <Check className="w-4 h-4 text-emerald-400" /> : <Copy className="w-4 h-4" />}
                </button>
              </div>
            </div>

            {/* Code Body */}
            <div className="p-6 font-mono text-xs sm:text-sm leading-relaxed overflow-x-auto text-slate-200 bg-slate-950/90 flex-1">
              <pre dir="ltr" className="text-left font-mono">
                <code>
                  <span className="text-fuchsia-400 font-bold">melhem</span> <span className="text-amber-300 font-bold">sahar_sahar</span>() &#123;{'\n'}
                  {'    '}<span className="text-slate-500 italic"># تعريف متغير وثابت ديناميكي</span>{'\n'}
                  {'    '}<span className="text-fuchsia-400 font-bold">khayala</span> stays_up = <span className="text-purple-300 font-bold">0</span>;{'\n'}
                  {'    '}<span className="text-fuchsia-400 font-bold">nour_el_shams</span> limit = <span className="text-purple-300 font-bold">3</span>;{'\n'}
                  {'\n'}
                  {'    '}<span className="text-slate-500 italic"># حلقة سهر تكرارية موسيقية</span>{'\n'}
                  {'    '}<span className="text-pink-400 font-bold">sahar</span> (stays_up &lt; limit) &#123;{'\n'}
                  {'        '}stays_up = stays_up + <span className="text-purple-300 font-bold">1</span>;{'\n'}
                  {'        '}<span className="text-amber-300 font-bold">daqet_galbi</span>(<span className="text-emerald-300">"السهر ليلى... نغمة رقم "</span> + stays_up);{'\n'}
                  {'    '}&#125;{'\n'}
                  {'\n'}
                  {'    '}<span className="text-slate-500 italic"># معالجة استثناءات راقية (جرّب ثم سامح)</span>{'\n'}
                  {'    '}<span className="text-pink-400 font-bold">jarrib</span> &#123;{'\n'}
                  {'        '}<span className="text-fuchsia-400 font-bold">khayala</span> is_love = <span className="text-amber-400 font-bold">akid</span>;{'\n'}
                  {'        '}<span className="text-amber-300 font-bold">hobbi_mesh_haky</span>(is_love == <span className="text-amber-400 font-bold">akid</span>);{'\n'}
                  {'        '}<span className="text-amber-300 font-bold">daqet_galbi</span>(<span className="text-emerald-300">"الحب مش حكي، تم إثبات الصدق بنجاح!"</span>);{'\n'}
                  {'    '}&#125; <span className="text-pink-400 font-bold">samah</span> (drama) &#123;{'\n'}
                  {'        '}<span className="text-amber-300 font-bold">daqet_galbi</span>(<span className="text-emerald-300">"تم تجاوز وتسامح: "</span> + drama);{'\n'}
                  {'    '}&#125;{'\n'}
                  &#125;
                </code>
              </pre>
            </div>

            {/* Bottom info banner */}
            <div className="px-5 py-3 bg-slate-900/60 border-t border-white/5 text-xs text-slate-400 flex items-center justify-between">
              <span>الصياغة: موسيقية مستوحاة من باسكال مشعلاني</span>
              <span className="font-mono text-fuchsia-400">Lexer &amp; Parser &bull; Ready</span>
            </div>

          </div>

          {/* Right Side: Target Transpiled Code */}
          <div className="flex flex-col rounded-3xl bg-slate-950 border border-white/10 overflow-hidden shadow-2xl">
            
            {/* Target Selector Tabs */}
            <div className="px-4 py-3 bg-slate-900/90 border-b border-white/10 flex flex-wrap items-center justify-between gap-2">
              <div className="flex flex-wrap items-center gap-1.5">
                {PLAYGROUND_TARGETS.map((target) => (
                  <button
                    key={target.id}
                    onClick={() => setSelectedTargetId(target.id)}
                    className={`flex items-center gap-1.5 px-3 py-1.5 rounded-xl text-xs font-semibold transition-all cursor-pointer ${
                      selectedTargetId === target.id
                        ? 'bg-fuchsia-600 text-white shadow-md shadow-fuchsia-600/30'
                        : 'bg-white/5 hover:bg-white/10 text-slate-300'
                    }`}
                  >
                    <span>{target.icon}</span>
                    <span>{target.name}</span>
                  </button>
                ))}
              </div>

              <button
                onClick={handleCopyTarget}
                className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 text-slate-200 text-xs font-medium transition-colors cursor-pointer"
                title="نسخ الشفرة المترجمة"
              >
                {copiedTarget ? (
                  <>
                    <Check className="w-3.5 h-3.5 text-emerald-400" />
                    <span className="text-emerald-400">تم النسخ</span>
                  </>
                ) : (
                  <>
                    <Copy className="w-3.5 h-3.5" />
                    <span>نسخ</span>
                  </>
                )}
              </button>
            </div>

            {/* Transpiled Output Code Area */}
            <div className="p-6 font-mono text-xs sm:text-sm leading-relaxed overflow-x-auto text-slate-200 bg-slate-950/90 flex-1">
              <pre dir="ltr" className="text-left font-mono">
                <code>{currentTarget.code}</code>
              </pre>
            </div>

            {/* Bottom Target Status */}
            <div className="px-5 py-3 bg-slate-900/60 border-t border-white/5 text-xs text-slate-400 flex items-center justify-between">
              <span className="flex items-center gap-2">
                <span className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
                <span>الهدف الحالي: {currentTarget.name} ({currentTarget.filename})</span>
              </span>
              <span className="font-mono text-amber-300">Clean AST Codegen</span>
            </div>

          </div>

        </div>

      </div>
    </section>
  );
};
