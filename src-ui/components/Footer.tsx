import React from 'react';
import { Mic2, ExternalLink } from 'lucide-react';
import { GithubIcon } from './icons/GithubIcon';

export const Footer: React.FC = () => {
  return (
    <footer className="relative border-t border-white/10 bg-slate-950 pt-16 pb-12 overflow-hidden" id="footer">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        <div className="grid grid-cols-1 md:grid-cols-4 gap-10 pb-12 border-b border-white/10">
          
          {/* Brand Col */}
          <div className="md:col-span-2 space-y-4">
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-2xl bg-gradient-to-tr from-fuchsia-600 to-amber-400 p-[2px]">
                <div className="w-full h-full bg-slate-950 rounded-[14px] flex items-center justify-center">
                  <Mic2 className="w-5 h-5 text-fuchsia-400" />
                </div>
              </div>
              <span className="text-2xl font-black tracking-tight text-white">
                باسكاليلانغ
              </span>
            </div>

            <p className="text-sm text-slate-400 max-w-md leading-relaxed font-light">
              لغة برمجة متطورة صُممت بقلب وروح اللحن والأغنية اللبنانية، لتمكن المطورين من الكتابة بحرية ومرونة وترجمتها لأي بيئة عمل أو منصة تشغيلية.
            </p>

            <div className="flex items-center gap-3 pt-2">
              <a
                href="https://github.com/mi4874270/pascalelang"
                target="_blank"
                rel="noreferrer"
                className="flex items-center gap-2 px-3 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs text-slate-300 hover:text-white transition-colors"
              >
                <GithubIcon className="w-4 h-4" />
                <span>GitHub Repository</span>
              </a>
              <span className="text-xs text-amber-400 font-mono">v1.0.0</span>
            </div>
          </div>

          {/* Quick Links */}
          <div className="space-y-3">
            <h4 className="text-sm font-bold text-white uppercase tracking-wider">
              روابط سريعة
            </h4>
            <ul className="space-y-2 text-sm text-slate-400">
              <li>
                <a href="#hero" className="hover:text-fuchsia-400 transition-colors">
                  الرئيسية
                </a>
              </li>
              <li>
                <a href="#story" className="hover:text-fuchsia-400 transition-colors">
                  عن المفهوم الفني
                </a>
              </li>
              <li>
                <a href="#keywords" className="hover:text-fuchsia-400 transition-colors">
                  الكلمات المفتاحية
                </a>
              </li>
              <li>
                <a href="#playground" className="hover:text-fuchsia-400 transition-colors">
                  المترجم التفاعلي
                </a>
              </li>
              <li>
                <a href="#targets" className="hover:text-fuchsia-400 transition-colors">
                  اللغات المدعومة (13)
                </a>
              </li>
            </ul>
          </div>

          {/* Legal & Docs */}
          <div className="space-y-3">
            <h4 className="text-sm font-bold text-white uppercase tracking-wider">
              المستندات والرخصة
            </h4>
            <ul className="space-y-2 text-sm text-slate-400">
              <li>
                <a
                  href="https://github.com/mi4874270/pascalelang/blob/master/LICENSE"
                  target="_blank"
                  rel="noreferrer"
                  className="flex items-center gap-1.5 hover:text-fuchsia-400 transition-colors"
                >
                  <span>رخصة Apache 2.0</span>
                  <ExternalLink className="w-3 h-3 text-slate-500" />
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/mi4874270/pascalelang#readme"
                  target="_blank"
                  rel="noreferrer"
                  className="flex items-center gap-1.5 hover:text-fuchsia-400 transition-colors"
                >
                  <span>مستندات التوثيق الرسمية</span>
                  <ExternalLink className="w-3 h-3 text-slate-500" />
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/mi4874270/pascalelang/tree/master/examples"
                  target="_blank"
                  rel="noreferrer"
                  className="flex items-center gap-1.5 hover:text-fuchsia-400 transition-colors"
                >
                  <span>أمثلة الكود والمشاريع</span>
                  <ExternalLink className="w-3 h-3 text-slate-500" />
                </a>
              </li>
            </ul>
          </div>

        </div>

        {/* Bottom credits */}
        <div className="pt-8 flex flex-col sm:flex-row items-center justify-between gap-4 text-xs text-slate-400">
          <p className="flex items-center gap-1 text-center sm:text-right">
            <span>&copy; 2026 باسكاليلانغ. جميع الحقوق محفوظة.</span>
            <span>مستوحاة بكل فخر من مسيرة وأناقة باسكال مشعلاني 🎤✨</span>
          </p>
          <div className="flex items-center gap-4">
            <span className="text-slate-500 font-mono">Transpiled to 13 Targets</span>
          </div>
        </div>

      </div>
    </footer>
  );
};
