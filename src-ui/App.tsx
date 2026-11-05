import React from 'react';
import { Navbar } from './components/Navbar';
import { Hero } from './components/Hero';
import { StorySection } from './components/StorySection';
import { KeywordsSection } from './components/KeywordsSection';
import { InteractiveEditor } from './components/InteractiveEditor';
import { TargetsGrid } from './components/TargetsGrid';
import { CliQuickStart } from './components/CliQuickStart';
import { Footer } from './components/Footer';

export const App: React.FC = () => {
  return (
    <div className="min-h-screen flex flex-col bg-[#07050d] text-slate-100 selection:bg-fuchsia-600 selection:text-white">
      {/* Top Navbar */}
      <Navbar />

      {/* Main Content Sections */}
      <main className="flex-1">
        <Hero />
        <StorySection />
        <KeywordsSection />
        <InteractiveEditor />
        <TargetsGrid />
        <CliQuickStart />
      </main>

      {/* Footer */}
      <Footer />
    </div>
  );
};

export default App;
