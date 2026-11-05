import React from 'react';
import { Sparkles, Download, ArrowLeft, Music, Disc3 } from 'lucide-react';

export const Hero: React.FC = () => {
  return (
    <section className="relative pt-12 pb-20 md:pt-20 md:pb-32 overflow-hidden" id="hero">
      {/* Background ambient lighting */}
      <div className="absolute top-1/4 right-5 w-96 h-96 bg-fuchsia-600/20 rounded-full blur-3xl pointer-events-none -z-10" />
      <div className="absolute bottom-10 left-5 w-96 h-96 bg-amber-500/15 rounded-full blur-3xl pointer-events-none -z-10" />

      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="grid grid-cols-1 lg:grid-cols-12 gap-12 lg:gap-8 items-center">
          
          {/* Left / Main text content (in RTL: right side of the screen) */}
          <div className="lg:col-span-7 flex flex-col items-start space-y-6">
            
            {/* Version Badge */}
            <div className="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-white/5 border border-fuchsia-500/30 text-amber-300 text-xs sm:text-sm font-medium backdrop-blur-md shadow-inner shadow-fuchsia-500/10 hover:border-fuchsia-500/60 transition-colors">
              <Sparkles className="w-4 h-4 text-amber-400 animate-pulse" />
              <span>إصدار 1.0.0 المستوحى من مسيرة الفنانة باسكال مشعلاني</span>
            </div>

            {/* Headline */}
            <h1 className="text-4xl sm:text-5xl lg:text-6xl font-black tracking-tight leading-[1.18] sm:leading-[1.15]">
              <span className="block text-slate-100">البرمجة بإحساس اللحن</span>
              <span className="bg-gradient-to-l from-amber-300 via-pink-400 to-fuchsia-500 bg-clip-text text-transparent">
                وأناقة الكلمة الموسيقية
              </span>
            </h1>

            {/* Description */}
            <p className="text-lg sm:text-xl text-slate-300 leading-relaxed max-w-2xl font-light">
              لغة <strong className="text-white font-semibold">باسكاليلانغ (Pascalelang)</strong> هي لغة برمجة عالية المستوى وعابرة للمنصات، تترجم صياغتها المستوحاة من روائع أعمال الفنانة اللبنانية باسكال مشعلاني إلى <span className="text-amber-300 font-semibold underline decoration-amber-400/40 decoration-2 underline-offset-4">13 لغة برمجية كاملة</span>، بكل مرونة وقوة ودون أي قيود بيئية.
            </p>

            {/* Action Buttons */}
            <div className="flex flex-wrap items-center gap-4 pt-2 w-full sm:w-auto">
              <a
                href="https://github.com/mi4874270/pascalelang"
                target="_blank"
                rel="noreferrer"
                className="flex items-center justify-center gap-3 px-7 py-4 rounded-2xl bg-gradient-to-l from-fuchsia-600 via-pink-600 to-amber-500 text-white font-bold text-base shadow-xl shadow-pink-600/30 hover:shadow-pink-600/50 hover:scale-105 active:scale-95 transition-all w-full sm:w-auto"
              >
                <span>ابدأ الآن على GitHub</span>
                <Download className="w-5 h-5" />
              </a>

              <a
                href="#playground"
                className="flex items-center justify-center gap-3 px-7 py-4 rounded-2xl bg-slate-900/80 hover:bg-slate-800 border border-white/10 hover:border-fuchsia-500/40 text-slate-200 hover:text-white font-semibold text-base backdrop-blur-md hover:scale-105 active:scale-95 transition-all w-full sm:w-auto"
              >
                <span>شاهد الترجمة الحية</span>
                <ArrowLeft className="w-5 h-5 text-fuchsia-400" />
              </a>
            </div>

            {/* Quick Metrics / Highlights */}
            <div className="grid grid-cols-3 gap-3 pt-6 border-t border-white/10 w-full max-w-xl">
              <div className="flex flex-col">
                <span className="text-2xl sm:text-3xl font-black text-amber-400 font-mono">13</span>
                <span className="text-xs sm:text-sm text-slate-400">لغة هدف مدعومة</span>
              </div>
              <div className="flex flex-col border-r border-white/10 pr-4">
                <span className="text-2xl sm:text-3xl font-black text-fuchsia-400 font-mono">0</span>
                <span className="text-xs sm:text-sm text-slate-400">مكتبات خارجية لـ Bash</span>
              </div>
              <div className="flex flex-col border-r border-white/10 pr-4">
                <span className="text-2xl sm:text-3xl font-black text-pink-400 font-mono">100%</span>
                <span className="text-xs sm:text-sm text-slate-400">أناقة موسيقية لبنانية</span>
              </div>
            </div>

          </div>

          {/* Right / Hero visual image container */}
          <div className="lg:col-span-5 flex justify-center items-center relative">
            
            {/* Outer Glowing Frame */}
            <div className="relative group max-w-md w-full">
              
              {/* Radial backdrop halo */}
              <div className="absolute -inset-1.5 bg-gradient-to-r from-fuchsia-600 via-pink-600 to-amber-500 rounded-3xl blur-xl opacity-70 group-hover:opacity-100 transition duration-1000 group-hover:duration-200" />

              {/* Card Container */}
              <div className="relative rounded-3xl bg-slate-950 p-3 sm:p-4 border border-white/15 overflow-hidden shadow-2xl">
                
                {/* Visual Image with modern fetchpriority */}
                <div className="relative aspect-[4/5] rounded-2xl overflow-hidden bg-slate-900">
                  <img
                    src="https://pascale-machaalani-fans-mi4874270.vercel.app/pascale_machaalani_2025_2.jpg"
                    alt="باسكال مشعلاني ملهمة لغة باسكاليلانغ 2025"
                    className="w-full h-full object-cover object-top transform group-hover:scale-105 transition-transform duration-700"
                    fetchPriority="high"
                    width={500}
                    height={625}
                  />

                  {/* Gradient shadow overlay at the bottom */}
                  <div className="absolute inset-0 bg-gradient-to-t from-slate-950/90 via-slate-950/20 to-transparent" />

                  {/* Floating decorative badge: Sahar Sahar */}
                  <div className="absolute bottom-4 right-4 left-4 p-3.5 rounded-xl bg-slate-900/80 backdrop-blur-md border border-white/15 flex items-center justify-between">
                    <div className="flex items-center gap-3">
                      <div className="w-10 h-10 rounded-lg bg-fuchsia-500/20 border border-fuchsia-500/30 flex items-center justify-center">
                        <Music className="w-5 h-5 text-fuchsia-400" />
                      </div>
                      <div>
                        <p className="text-xs text-amber-300 font-medium">سهر سهر (1991)</p>
                        <p className="text-sm font-bold text-white">sahar_sahar() ➔ main()</p>
                      </div>
                    </div>
                    <span className="text-[11px] font-mono px-2 py-1 rounded bg-white/10 text-slate-300">
                      .paslang
                    </span>
                  </div>
                </div>

                {/* Floating pill on top corner */}
                <div className="absolute top-6 left-6 px-3 py-1.5 rounded-full bg-slate-950/80 backdrop-blur-md border border-amber-400/30 flex items-center gap-2 shadow-lg">
                  <Disc3 className="w-4 h-4 text-amber-400 animate-spin" style={{ animationDuration: '6s' }} />
                  <span className="text-xs font-semibold text-white">باسكال مشعلاني 2025</span>
                </div>

              </div>
            </div>

          </div>

        </div>
      </div>
    </section>
  );
};
