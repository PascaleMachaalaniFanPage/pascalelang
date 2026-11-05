import React, { useState } from 'react';
import { KEYWORDS_DATA, KeywordItem } from '../data/keywordsData';
import { Music, Copy, Check } from 'lucide-react';

export const KeywordsSection: React.FC = () => {
  const [activeCategory, setActiveCategory] = useState<string>('all');
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const categories = [
    { id: 'all', label: 'جميع المفردات' },
    { id: 'core', label: 'الدوال والنواة' },
    { id: 'types', label: 'المتغيرات والثوابت' },
    { id: 'flow', label: 'الشروط والتكرار' },
    { id: 'error', label: 'معالجة الأخطاء' },
  ];

  const filteredKeywords = activeCategory === 'all'
    ? KEYWORDS_DATA
    : KEYWORDS_DATA.filter((k) => k.category === activeCategory);

  const handleCopy = (id: string, text: string) => {
    navigator.clipboard.writeText(text);
    setCopiedId(id);
    setTimeout(() => setCopiedId(null), 2000);
  };

  return (
    <section className="relative py-20 sm:py-28 border-t border-white/5 bg-slate-950/40" id="keywords">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        {/* Section Title */}
        <div className="text-center max-w-3xl mx-auto space-y-4 mb-12">
          <div className="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full bg-amber-500/10 border border-amber-500/20 text-amber-300 text-xs sm:text-sm font-semibold">
            <Music className="w-3.5 h-3.5" />
            <span>مفردات الصياغة الموسيقية</span>
          </div>
          <h2 className="text-3xl sm:text-4xl lg:text-5xl font-black tracking-tight text-white">
            كلمات مفتاحية من نبض الفن والأغاني
          </h2>
          <p className="text-base sm:text-lg text-slate-300 leading-relaxed font-light">
            كل كلمة في صياغة لغة باسكاليلانغ تحمل في طياتها نغمة موسيقية وذكرى فنية من تاريخ باسكال مشعلاني، مع مكافئ برمجي قياسي مفهوم لجميع المطورين.
          </p>

          {/* Category Tabs */}
          <div className="flex flex-wrap items-center justify-center gap-2 pt-6">
            {categories.map((cat) => (
              <button
                key={cat.id}
                onClick={() => setActiveCategory(cat.id)}
                className={`px-4 py-2 rounded-xl text-xs sm:text-sm font-semibold transition-all duration-200 cursor-pointer ${
                  activeCategory === cat.id
                    ? 'bg-gradient-to-l from-fuchsia-600 to-amber-500 text-white shadow-lg shadow-pink-500/20 scale-105'
                    : 'bg-white/5 hover:bg-white/10 text-slate-300 border border-white/10 hover:border-white/20'
                }`}
              >
                {cat.label}
              </button>
            ))}
          </div>
        </div>

        {/* Grid of Keywords */}
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {filteredKeywords.map((kw: KeywordItem) => {
            const isCopied = copiedId === kw.id;
            return (
              <div
                key={kw.id}
                className="p-6 rounded-2xl bg-slate-900/60 hover:bg-slate-900/90 border border-white/10 hover:border-fuchsia-500/40 transition-all duration-300 shadow-xl flex flex-col justify-between group"
              >
                <div className="space-y-4">
                  
                  {/* Top Bar: Name + Album badge */}
                  <div className="flex items-center justify-between">
                    <span className="font-mono text-lg font-bold text-amber-300 group-hover:text-amber-200">
                      {kw.name}
                    </span>
                    {kw.albumYear && (
                      <span className="text-[11px] font-semibold px-2.5 py-1 rounded-full bg-fuchsia-500/10 border border-fuchsia-500/20 text-fuchsia-300">
                        {kw.albumYear}
                      </span>
                    )}
                  </div>

                  {/* Description */}
                  <p className="text-sm text-slate-300 leading-relaxed font-light">
                    {kw.desc}
                  </p>

                  {/* Equivalent Mapping */}
                  <div className="p-3 rounded-xl bg-slate-950/80 border border-white/5 flex items-center justify-between text-xs">
                    <span className="text-slate-400 font-medium">المكافئ البرمجي:</span>
                    <span className="font-mono font-bold text-fuchsia-400 bg-fuchsia-500/10 px-2 py-0.5 rounded">
                      {kw.equivalent}
                    </span>
                  </div>

                </div>

                {/* Bottom Snippet Copy */}
                <div className="pt-4 mt-4 border-t border-white/10 flex items-center justify-between">
                  <code className="text-xs font-mono text-slate-300 truncate max-w-[200px]">
                    {kw.exampleSnippet}
                  </code>
                  <button
                    onClick={() => handleCopy(kw.id, kw.exampleSnippet)}
                    className="p-2 rounded-lg bg-white/5 hover:bg-white/10 text-slate-300 hover:text-white transition-colors cursor-pointer"
                    title="نسخ نموذج الكود"
                  >
                    {isCopied ? (
                      <Check className="w-4 h-4 text-emerald-400" />
                    ) : (
                      <Copy className="w-4 h-4" />
                    )}
                  </button>
                </div>

              </div>
            );
          })}
        </div>

      </div>
    </section>
  );
};
