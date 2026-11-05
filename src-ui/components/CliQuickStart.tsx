import React, { useState } from 'react';
import { Terminal, Copy, Check } from 'lucide-react';

export const CliQuickStart: React.FC = () => {
  const [copiedIndex, setCopiedIndex] = useState<number | null>(null);

  const steps = [
    {
      title: '1. بناء وتجهيز مجمع باسكاليلانغ',
      desc: 'قم بسحب المستودع وبناء مجمع اللغة باستخدام Cargo و Rust:',
      cmd: 'git clone https://github.com/mi4874270/pascalelang.git\ncd pascalelang\ncargo build --release',
    },
    {
      title: '2. تشغيل برنامج باسكاليلانغ مباشرة في الذاكرة (Run)',
      desc: 'تنفيذ كود .paslang مباشرة باستخدام بيئة الهدف (بايثون هو الهدف الافتراضي):',
      cmd: './target/release/pascalelang run examples/comprehensive_test.paslang',
    },
    {
      title: '3. ترجمة الكود واستخراج ملف المصدر (Transpile)',
      desc: 'ترجمة الكود الموسيقي وحفظه كملف برمجي في أي لغة من اللغات الـ 13:',
      cmd: './target/release/pascalelang transpile examples/comprehensive_test.paslang --target rust -o output.rs',
    },
    {
      title: '4. فحص الرموز والمفردات النحوية (Tokens)',
      desc: 'استعراض تحليل المفردات المعجمية الناتجة عن Lexer:',
      cmd: './target/release/pascalelang tokens examples/comprehensive_test.paslang',
    },
  ];

  const handleCopy = (index: number, text: string) => {
    navigator.clipboard.writeText(text);
    setCopiedIndex(index);
    setTimeout(() => setCopiedIndex(null), 2000);
  };

  return (
    <section className="relative py-20 sm:py-28 border-t border-white/5" id="cli">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        {/* Section Header */}
        <div className="text-center max-w-3xl mx-auto space-y-4 mb-14">
          <div className="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full bg-cyan-500/10 border border-cyan-500/20 text-cyan-300 text-xs sm:text-sm font-semibold">
            <Terminal className="w-3.5 h-3.5" />
            <span>للمطورين ومهندسي الأنظمة</span>
          </div>
          <h2 className="text-3xl sm:text-4xl lg:text-5xl font-black tracking-tight text-white">
            دليل البدء والتشغيل عبر سطر الأوامر (CLI)
          </h2>
          <p className="text-base sm:text-lg text-slate-300 leading-relaxed font-light">
            مجمع باسكاليلانغ يوفر واجهة سطر أوامر (CLI) خارقة السرعة ومبنية بلغة Rust، تدعم التشغيل الفوري والترجمة متعددة الأهداف وعرض شجرة الإعراب.
          </p>
        </div>

        {/* Steps Grid */}
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          {steps.map((step, idx) => {
            const isCopied = copiedIndex === idx;
            return (
              <div
                key={idx}
                className="p-6 rounded-2xl bg-slate-900/40 hover:bg-slate-900/70 border border-white/10 hover:border-cyan-500/30 transition-all duration-300 shadow-xl flex flex-col justify-between"
              >
                <div className="space-y-3">
                  <h3 className="text-lg font-bold text-white flex items-center gap-2">
                    <span className="w-2 h-2 rounded-full bg-cyan-400" />
                    <span>{step.title}</span>
                  </h3>
                  <p className="text-sm text-slate-300 font-light leading-relaxed">
                    {step.desc}
                  </p>
                </div>

                <div className="mt-4 pt-4 border-t border-white/5">
                  <div className="relative group/cmd rounded-xl bg-slate-950 p-4 border border-white/10">
                    <pre dir="ltr" className="text-xs sm:text-sm font-mono text-cyan-300 overflow-x-auto text-left">
                      <code>{step.cmd}</code>
                    </pre>

                    <button
                      onClick={() => handleCopy(idx, step.cmd)}
                      className="absolute top-3 right-3 p-2 rounded-lg bg-white/5 hover:bg-white/15 text-slate-300 hover:text-white transition-colors cursor-pointer"
                      title="نسخ الأمر"
                    >
                      {isCopied ? (
                        <Check className="w-4 h-4 text-emerald-400" />
                      ) : (
                        <Copy className="w-4 h-4" />
                      )}
                    </button>
                  </div>
                </div>
              </div>
            );
          })}
        </div>

      </div>
    </section>
  );
};
