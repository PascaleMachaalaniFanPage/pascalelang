import React, { useState } from 'react';
import { Mic2, Menu, X, Sparkles, Terminal, Code2, Layers, BookOpen } from 'lucide-react';
import { GithubIcon } from './icons/GithubIcon';

export const Navbar: React.FC = () => {
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

  const navLinks = [
    { label: 'المفهوم الفني', href: '#story', icon: Sparkles },
    { label: 'الكلمات المفتاحية', href: '#keywords', icon: Code2 },
    { label: 'المحرر التفاعلي', href: '#playground', icon: Terminal },
    { label: 'اللغات المدعومة', href: '#targets', icon: Layers },
    { label: 'دليل التشغيل', href: '#cli', icon: BookOpen },
  ];

  return (
    <header className="sticky top-0 z-50 w-full backdrop-blur-xl bg-slate-950/70 border-b border-white/10 transition-all">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="flex items-center justify-between h-20">
          
          {/* Logo */}
          <a href="#" className="flex items-center gap-3 group focus:outline-none">
            <div className="w-11 h-11 rounded-2xl bg-gradient-to-tr from-fuchsia-600 via-pink-500 to-amber-400 p-[2px] shadow-lg shadow-fuchsia-500/20 group-hover:shadow-fuchsia-500/40 transition-all duration-300">
              <div className="w-full h-full bg-slate-950 rounded-[14px] flex items-center justify-center">
                <Mic2 className="w-5 h-5 text-fuchsia-400 group-hover:scale-110 transition-transform" />
              </div>
            </div>
            <div className="flex flex-col">
              <span className="text-xl sm:text-2xl font-black tracking-tight bg-gradient-to-l from-white via-slate-100 to-fuchsia-400 bg-clip-text text-transparent">
                باسكاليلانغ
              </span>
              <span className="text-[10px] font-mono tracking-widest text-amber-400/80 uppercase">
                Pascalelang v1.0
              </span>
            </div>
          </a>

          {/* Desktop Navigation */}
          <nav className="hidden md:flex items-center gap-1 lg:gap-2">
            {navLinks.map((link) => (
              <a
                key={link.href}
                href={link.href}
                className="px-3.5 py-2 rounded-xl text-sm font-medium text-slate-300 hover:text-white hover:bg-white/5 transition-colors"
              >
                {link.label}
              </a>
            ))}
          </nav>

          {/* CTA & GitHub */}
          <div className="hidden sm:flex items-center gap-3">
            <a
              href="https://github.com/mi4874270/pascalelang"
              target="_blank"
              rel="noreferrer"
              className="flex items-center gap-2 px-4 py-2.5 rounded-xl bg-white/5 hover:bg-white/10 border border-white/10 hover:border-white/20 text-slate-200 text-sm font-medium transition-all shadow-sm hover:scale-105"
            >
              <GithubIcon className="w-4 h-4 text-white" />
              <span>GitHub</span>
            </a>

            <a
              href="#playground"
              className="flex items-center gap-2 px-5 py-2.5 rounded-xl bg-gradient-to-l from-fuchsia-600 via-pink-600 to-amber-500 text-white text-sm font-bold shadow-lg shadow-pink-500/25 hover:shadow-pink-500/40 hover:scale-105 transition-all"
            >
              <Terminal className="w-4 h-4" />
              <span>جرّب المترجم</span>
            </a>
          </div>

          {/* Mobile menu button */}
          <div className="md:hidden flex items-center gap-2">
            <button
              onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
              className="p-2.5 rounded-xl bg-white/5 border border-white/10 text-slate-300 hover:text-white"
              aria-label="القائمة الرئيسية"
            >
              {mobileMenuOpen ? <X className="w-6 h-6" /> : <Menu className="w-6 h-6" />}
            </button>
          </div>
        </div>
      </div>

      {/* Mobile Drawer */}
      {mobileMenuOpen && (
        <div className="md:hidden border-b border-white/10 bg-slate-950/95 backdrop-blur-2xl px-4 pt-3 pb-6 space-y-2">
          {navLinks.map((link) => {
            const Icon = link.icon;
            return (
              <a
                key={link.href}
                href={link.href}
                onClick={() => setMobileMenuOpen(false)}
                className="flex items-center gap-3 px-4 py-3 rounded-xl text-base font-medium text-slate-200 hover:bg-white/5 hover:text-fuchsia-400 transition-colors"
              >
                <Icon className="w-5 h-5 text-fuchsia-400" />
                <span>{link.label}</span>
              </a>
            );
          })}
          <div className="pt-4 border-t border-white/10 flex flex-col gap-2">
            <a
              href="https://github.com/mi4874270/pascalelang"
              target="_blank"
              rel="noreferrer"
              className="flex items-center justify-center gap-2 w-full py-3 rounded-xl bg-white/5 border border-white/10 text-white font-medium text-sm"
            >
              <GithubIcon className="w-5 h-5" />
              <span>مستودع الكود على GitHub</span>
            </a>
            <a
              href="#playground"
              onClick={() => setMobileMenuOpen(false)}
              className="flex items-center justify-center gap-2 w-full py-3 rounded-xl bg-gradient-to-l from-fuchsia-600 to-amber-500 text-white font-bold text-sm"
            >
              <Terminal className="w-5 h-5" />
              <span>تجربة المترجم التفاعلي</span>
            </a>
          </div>
        </div>
      )}
    </header>
  );
};
