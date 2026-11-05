import React from 'react';
import { GitFork, Cpu, Sparkles, HeartHandshake, TerminalSquare } from 'lucide-react';

export const StorySection: React.FC = () => {
  const features = [
    {
      icon: GitFork,
      title: 'ترجمة متعددة الأهداف (13 لغة)',
      desc: 'اكتب كودك الموسيقي مرة واحدة، ودع باسكاليلانغ تترجمه إلى بايثون، جافاسكربت، تايب سكريبت، جو، بي إتش بي، سي بلس بلس، جافا، روبي، كوتلن، رست، سي شارب، دارت، أو شيل باش!',
      color: 'from-fuchsia-500/20 to-pink-500/20 border-fuchsia-500/30 text-fuchsia-400',
    },
    {
      icon: Cpu,
      title: 'تكامل ديناميكي شامل (Duck Typing)',
      desc: 'تتجاوز باسكاليلانغ قيود الأنواع الثابتة الصارمة في جافا، سي بلس بلس، ورست من خلال محاكي قيمة ديناميكي Val يتعامل مع الأرقام والنصوص والمصفوفات بذكاء مطلق.',
      color: 'from-amber-500/20 to-yellow-500/20 border-amber-500/30 text-amber-400',
    },
    {
      icon: HeartHandshake,
      title: 'معالجة استثناءات راقية (jarrib & samah)',
      desc: 'بدلاً من try و catch الجافة، صُممت باسكاليلانغ بعبارة "جرّب" لتنفيذ الكود و"سامح" لالتقاط أي خطأ برمجياً وتجاوزه برقي ومسامحة تامة دون توقف النظام.',
      color: 'from-pink-500/20 to-rose-500/20 border-pink-500/30 text-pink-400',
    },
    {
      icon: TerminalSquare,
      title: 'توليد Bash نقي بدون أي أدوات خارجية',
      desc: 'مولد كود شيل الباش (Bash) يترجم كافة العمليات الحسابية والتقريب والمصفوفات باستخدام دوال الشيل المدمجة فقط وبدون الحاجة لـ bc أو awk أو أدوات خارجية.',
      color: 'from-emerald-500/20 to-teal-500/20 border-emerald-500/30 text-emerald-400',
    },
  ];

  return (
    <section className="relative py-20 sm:py-28 border-t border-white/5" id="story">
      {/* Background radial glow */}
      <div className="absolute top-1/2 left-0 w-80 h-80 bg-fuchsia-500/10 rounded-full blur-3xl pointer-events-none -z-10" />

      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        {/* Section Header */}
        <div className="text-center max-w-3xl mx-auto space-y-4 mb-16">
          <div className="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full bg-fuchsia-500/10 border border-fuchsia-500/20 text-fuchsia-300 text-xs sm:text-sm font-semibold">
            <Sparkles className="w-3.5 h-3.5" />
            <span>المفهوم والرؤية الفنية</span>
          </div>
          <h2 className="text-3xl sm:text-4xl lg:text-5xl font-black tracking-tight text-white">
            الجمال الفني يلتقي بالمنطق البرمجي الصارم
          </h2>
          <p className="text-base sm:text-lg text-slate-300 leading-relaxed font-light">
            تعد الفنانة اللبنانية باسكال مشعلاني رمزاً للأناقة والرقي الفني في الموسيقى العربية المعاصرة. تم تصميم لغة باسكاليلانغ لدمج هذا التراث الجمالي الغني في هندسة لغات البرمجة الحديثة.
          </p>
        </div>

        {/* Grid: Image & Feature Cards */}
        <div className="grid grid-cols-1 lg:grid-cols-12 gap-10 items-center">
          
          {/* Portrait Image container */}
          <div className="lg:col-span-5 flex justify-center">
            <div className="relative group w-full max-w-md">
              <div className="absolute -inset-1 bg-gradient-to-r from-amber-500 to-fuchsia-600 rounded-3xl blur-lg opacity-40 group-hover:opacity-75 transition duration-500" />
              <div className="relative rounded-3xl bg-slate-950 p-3 border border-white/10 overflow-hidden shadow-2xl">
                <div className="relative aspect-[3/4] rounded-2xl overflow-hidden bg-slate-900">
                  <img
                    src="https://pascale-machaalani-fans-mi4874270.vercel.app/pascale_machaalani_2025_3.jpg"
                    alt="باسكال مشعلاني تفاصيل فنية راقية"
                    className="w-full h-full object-cover object-center group-hover:scale-105 transition-transform duration-700"
                    loading="lazy"
                    width={450}
                    height={600}
                  />
                  <div className="absolute inset-0 bg-gradient-to-t from-slate-950/95 via-transparent to-transparent" />
                  
                  <div className="absolute bottom-5 right-5 left-5 p-4 rounded-2xl bg-slate-950/80 backdrop-blur-md border border-white/10">
                    <p className="text-xs font-mono text-amber-400">Pascale Machaalani Inspiration</p>
                    <h3 className="text-base font-bold text-white mt-1">
                      من ألبوم 1991 وحتى اليوم: رحلة إلهام تتجدد بالكود
                    </h3>
                  </div>
                </div>
              </div>
            </div>
          </div>

          {/* Feature Cards Grid */}
          <div className="lg:col-span-7 grid grid-cols-1 sm:grid-cols-2 gap-5">
            {features.map((feat, idx) => {
              const Icon = feat.icon;
              return (
                <div
                  key={idx}
                  className="p-6 rounded-2xl bg-slate-900/40 hover:bg-slate-900/70 border border-white/10 hover:border-fuchsia-500/30 transition-all duration-300 group shadow-lg flex flex-col justify-between"
                >
                  <div className="space-y-4">
                    <div className={`w-12 h-12 rounded-xl bg-gradient-to-br ${feat.color} border flex items-center justify-center group-hover:scale-110 transition-transform`}>
                      <Icon className="w-6 h-6" />
                    </div>
                    <h3 className="text-lg font-bold text-white group-hover:text-fuchsia-300 transition-colors">
                      {feat.title}
                    </h3>
                    <p className="text-sm text-slate-300 leading-relaxed font-light">
                      {feat.desc}
                    </p>
                  </div>
                </div>
              );
            })}
          </div>

        </div>

      </div>
    </section>
  );
};
