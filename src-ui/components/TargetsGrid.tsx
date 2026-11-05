import React, { useState } from 'react';
import { TARGETS_DATA, TargetLanguage } from '../data/targetsData';
import { Layers, Terminal } from 'lucide-react';

export const TargetsGrid: React.FC = () => {
  const [filter, setFilter] = useState<string>('all');

  const filterTabs = [
    { id: 'all', label: 'جميع اللغات (13)' },
    { id: 'interpreted', label: 'اللغات المفسرة والديناميكية' },
    { id: 'compiled', label: 'المجمعة الأصلية (Native)' },
    { id: 'vm', label: 'بيئات الـ Virtual Machine' },
    { id: 'shell', label: 'شيل والطرفية (Shell)' },
  ];

  const filteredTargets = filter === 'all'
    ? TARGETS_DATA
    : TARGETS_DATA.filter(t => t.category === filter);

  return (
    <section className="relative py-20 sm:py-28 border-t border-white/5 bg-slate-950/60" id="targets">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        {/* Section Header */}
        <div className="text-center max-w-3xl mx-auto space-y-4 mb-12">
          <div className="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full bg-emerald-500/10 border border-emerald-500/20 text-emerald-300 text-xs sm:text-sm font-semibold">
            <Layers className="w-3.5 h-3.5" />
            <span>قوة المترجم الشامل</span>
          </div>
          <h2 className="text-3xl sm:text-4xl lg:text-5xl font-black tracking-tight text-white">
            13 لغة مستهدفة بملف مصدر واحد
          </h2>
          <p className="text-base sm:text-lg text-slate-300 leading-relaxed font-light">
            صُمم المترجم (Transpiler) بنواة Rust هندسية تقوم بتحليل كود باسكاليلانغ إلى شجرة إعراب (AST) نظيفة ثم توليد كود أصيل ومتوافق تماماً مع معايير اللغات المستهدفة.
          </p>

          {/* Filter Tabs */}
          <div className="flex flex-wrap items-center justify-center gap-2 pt-6">
            {filterTabs.map((tab) => (
              <button
                key={tab.id}
                onClick={() => setFilter(tab.id)}
                className={`px-4 py-2 rounded-xl text-xs sm:text-sm font-semibold transition-all cursor-pointer ${
                  filter === tab.id
                    ? 'bg-gradient-to-l from-emerald-600 to-teal-500 text-white shadow-lg shadow-emerald-500/20 scale-105'
                    : 'bg-white/5 hover:bg-white/10 text-slate-300 border border-white/10'
                }`}
              >
                {tab.label}
              </button>
            ))}
          </div>
        </div>

        {/* 13 Target Cards Grid */}
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-5">
          {filteredTargets.map((target: TargetLanguage) => (
            <div
              key={target.id}
              className="p-5 rounded-2xl bg-slate-900/40 hover:bg-slate-900/80 border border-white/10 hover:border-emerald-500/30 transition-all duration-300 group shadow-lg flex flex-col justify-between"
            >
              <div className="space-y-3">
                
                {/* Header: Name + Badge */}
                <div className="flex items-center justify-between">
                  <h3 className="text-lg font-bold text-white group-hover:text-emerald-300 transition-colors">
                    {target.name}
                  </h3>
                  <span className={`text-[10px] font-mono px-2 py-0.5 rounded-full border bg-gradient-to-r ${target.badgeColor}`}>
                    {target.category.toUpperCase()}
                  </span>
                </div>

                <p className="text-xs font-semibold text-slate-400">
                  {target.tag}
                </p>

                {/* Description */}
                <p className="text-xs text-slate-300 leading-relaxed font-light">
                  {target.description}
                </p>

              </div>

              {/* CLI Command snippet */}
              <div className="pt-3 mt-4 border-t border-white/5">
                <div className="p-2 rounded-lg bg-slate-950 border border-white/5 flex items-center gap-2 text-[11px] font-mono text-emerald-400/90 overflow-x-auto">
                  <Terminal className="w-3.5 h-3.5 shrink-0 text-slate-500" />
                  <span className="truncate" dir="ltr">{target.executionSnippet}</span>
                </div>
              </div>

            </div>
          ))}
        </div>

      </div>
    </section>
  );
};
