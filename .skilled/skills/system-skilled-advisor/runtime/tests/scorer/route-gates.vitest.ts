// ───────────────────────────────────────────────────────────────────
// MODULE: Read-Only Route And Review-Loop Gates
// ───────────────────────────────────────────────────────────────────

import { describe, expect, it } from 'vitest';
import { readOnlyRouteAllowed } from '../../lib/scorer/fusion.js';
import { scoreExplicitLane } from '../../lib/scorer/lanes/explicit.js';
import { createFixtureProjection } from '../../lib/scorer/projection.js';
import type { CommandBridgeProjection } from '../../lib/scorer/projection.js';
import type { SkillProjection } from '../../lib/scorer/types.js';

function bridge(overrides: Partial<CommandBridgeProjection>): CommandBridgeProjection {
  return {
    id: 'command-doctor-ci-report',
    kind: 'command',
    family: 'system',
    category: 'command',
    name: '/doctor:ci report',
    description: '',
    keywords: ['ci switch report'],
    domains: ['doctor', 'command'],
    intentSignals: ['/doctor:ci report'],
    derivedTriggers: [],
    derivedKeywords: [],
    sourcePath: null,
    lifecycleStatus: 'active',
    ...overrides,
  };
}

function skill(id: string): SkillProjection {
  return {
    id,
    kind: 'skill',
    family: 'system',
    category: 'test',
    name: id,
    description: '',
    keywords: [],
    domains: [],
    intentSignals: [],
    derivedTriggers: [],
    derivedKeywords: [],
    sourcePath: `.skilled/skills/${id}/graph-metadata.json`,
    lifecycleStatus: 'active',
  };
}

describe('read-only command bridge exemption', () => {
  it('lets a read-only bridge answer a show prompt that carries its phrase', () => {
    expect(readOnlyRouteAllowed('show the ci switch report', bridge({ readOnly: true }))).toBe(true);
  });

  it('keeps a mutating bridge gated on the same prompt', () => {
    expect(readOnlyRouteAllowed('show the ci switch report', bridge({}))).toBe(false);
  });
});

describe('read-only prompt that carries the skill\'s own multi-word signal', () => {
  const bots: SkillProjection = { ...skill('system-skilled-bots'), intentSignals: ['bots grants', 'grants'] };

  it('lifts on the signal whether the list or show verb opens or closes the prompt', () => {
    expect(readOnlyRouteAllowed('list the bots grants', bots)).toBe(true);
    expect(readOnlyRouteAllowed('bots grants list', bots)).toBe(true);
    expect(readOnlyRouteAllowed('bots grants show?', bots)).toBe(true);
  });

  it('keeps the floor when the verb sits mid-prompt or only a single-word signal matches', () => {
    expect(readOnlyRouteAllowed('bots grants list for the whole team please', bots)).toBe(false);
    expect(readOnlyRouteAllowed('grants list', bots)).toBe(false);
  });
});

describe('read-only prompt that names a cli tool', () => {
  const widget: SkillProjection = { ...skill('cli-widget'), family: 'cli' };

  it('lets a cli skill answer a list prompt that names its tool', () => {
    expect(readOnlyRouteAllowed('list my widget worktrees and open a terminal in the new one', widget)).toBe(true);
  });

  it('keeps the floor when the prompt names no tool', () => {
    expect(readOnlyRouteAllowed('list my worktrees and open a terminal in the new one', widget)).toBe(false);
  });

  it('keeps a non-cli skill gated on its bare suffix', () => {
    expect(readOnlyRouteAllowed('list the doc templates', skill('sk-doc'))).toBe(false);
  });
});

describe('read-only prompt about captured decisions', () => {
  it('lets spec-kit answer a show prompt about its decision-capture queue', () => {
    expect(readOnlyRouteAllowed('show the decision capture queue for this project.', skill('system-spec-kit'))).toBe(true);
  });

  it('keeps another skill gated on the same prompt', () => {
    expect(readOnlyRouteAllowed('show the decision capture queue for this project.', skill('sk-code'))).toBe(false);
  });

  it('does not lift spec-kit for a research request that names the feature', () => {
    expect(readOnlyRouteAllowed('research how other tools handle decision capture in transcripts.', skill('system-spec-kit'))).toBe(false);
  });

  it('keeps spec-kit gated on a show prompt with no decision noun', () => {
    expect(readOnlyRouteAllowed('show the queue for this project.', skill('system-spec-kit'))).toBe(false);
  });
});

describe('read-only prompt that attaches to the operator\'s own Chrome', () => {
  it('lifts the browser hub when the prompt names the own-Chrome attach', () => {
    expect(readOnlyRouteAllowed('attach to my own chrome and inspect the signed-in dashboard.', skill('mcp-browser-use'))).toBe(true);
    expect(readOnlyRouteAllowed('attach with chrome_devtools_live and inspect the signed-in dashboard.', skill('mcp-browser-use'))).toBe(true);
  });

  it('keeps the browser hub floored on a signed-in page with no browser named', () => {
    expect(readOnlyRouteAllowed('inspect the signed-in dashboard and explain the revenue drop.', skill('mcp-browser-use'))).toBe(false);
  });

  it('keeps the browser hub floored on a question about Chrome itself', () => {
    expect(readOnlyRouteAllowed('explain what my logged-in chrome profiles sync between devices.', skill('mcp-browser-use'))).toBe(false);
  });
});

describe('read-only prompt that names an Aside CLI surface', () => {
  it('lifts the browser hub when a list, show or inspect verb meets an Aside noun', () => {
    expect(readOnlyRouteAllowed('list my aside sessions and inspect the one that is still running.', skill('mcp-browser-use'))).toBe(true);
    expect(readOnlyRouteAllowed('list the aside site skills and show me the gmail one.', skill('mcp-browser-use'))).toBe(true);
    expect(readOnlyRouteAllowed('list the aside hosts and pick the remote machine to run on.', skill('mcp-browser-use'))).toBe(true);
    expect(readOnlyRouteAllowed('tell me which aside account and profile my session would use.', skill('mcp-browser-use'))).toBe(true);
  });

  it('keeps the browser hub floored when aside is an ordinary word', () => {
    expect(readOnlyRouteAllowed('explain why the allocator sets aside memory for the cache.', skill('mcp-browser-use'))).toBe(false);
    expect(readOnlyRouteAllowed('list the tasks we set aside history for.', skill('mcp-browser-use'))).toBe(false);
  });

  it('keeps another skill gated on the same Aside prompt', () => {
    expect(readOnlyRouteAllowed('list my aside sessions.', skill('sk-code'))).toBe(false);
  });
});

describe('read-only prompt about the trigger index', () => {
  it('lets spec-kit answer an explain prompt about a trigger-index lookup', () => {
    expect(readOnlyRouteAllowed('explain which run-output files the trigger index omits.', skill('system-spec-kit'))).toBe(true);
  });

  it('keeps another skill gated on the same prompt', () => {
    expect(readOnlyRouteAllowed('explain which run-output files the trigger index omits.', skill('sk-doc'))).toBe(false);
  });

  it('leaves a drift question to the doctor hand-off', () => {
    expect(readOnlyRouteAllowed('explain trigger index drift and repair it.', skill('system-spec-kit'))).toBe(false);
  });

  it('keeps spec-kit gated on an explain prompt with no index noun', () => {
    expect(readOnlyRouteAllowed('explain which run-output files the lookup omits.', skill('system-spec-kit'))).toBe(false);
  });
});

describe('review-loop verb', () => {
  const projection = createFixtureProjection([skill('system-deep-loop'), skill('sk-code')]);

  function reviewLoopFires(prompt: string): boolean {
    return scoreExplicitLane(prompt.toLowerCase(), projection)
      .some((match) => match.skillId === 'system-deep-loop' && match.evidence.includes('review-loop'));
  }

  it('ignores a resume that is the topic of the review, not its verb', () => {
    expect(reviewLoopFires('Review whether the corpus already covers enough resume and continuation phrases.')).toBe(false);
  });

  it('still fires when the loop verb governs the review', () => {
    expect(reviewLoopFires('Resume the active deep-review lineage and append the next review artifact set.')).toBe(true);
  });

  it('reads the adverb iteratively as a loop word, like iterative', () => {
    expect(reviewLoopFires('Review this change iteratively using cli-opencode as the executor.')).toBe(true);
    expect(reviewLoopFires('Review this change iteratively.')).toBe(true);
  });

  it('keeps the adverb off a prompt that asks for no review', () => {
    expect(reviewLoopFires('Iteratively refine the CSS grid layout for the pricing page.')).toBe(false);
    expect(reviewLoopFires('Review this pull request for security issues.')).toBe(false);
  });
});

describe('research-loop verb', () => {
  const projection = createFixtureProjection([skill('system-deep-loop'), skill('sk-code')]);

  function researchLoopFires(prompt: string): boolean {
    return scoreExplicitLane(prompt.toLowerCase(), projection)
      .some((match) => match.skillId === 'system-deep-loop' && match.evidence.includes('research-loop'));
  }

  it('reads the adverb iteratively as a loop word, like iterative', () => {
    expect(researchLoopFires('Research the cache eviction bug iteratively.')).toBe(true);
  });

  it('keeps the adverb off a prompt that asks for no research', () => {
    expect(researchLoopFires('Iteratively tune the retry backoff in the fetch helper.')).toBe(false);
  });
});

describe('read-only question about git history', () => {
  it('lets sk-git answer a read-only question that names git or a history object', () => {
    for (const prompt of [
      'show the git log',
      'show me what changed in the last three commits',
      'compare branches main and develop',
    ]) {
      expect(readOnlyRouteAllowed(prompt, skill('sk-git'))).toBe(true);
    }
  });

  it('keeps sk-git floored on a prompt that only shares a word with git history', () => {
    for (const prompt of [
      'show me the plan',
      'explain how the decision tree branches are pruned',
      'explain who changed the lunch menu',
      'add a blame column to the incident report table',
    ]) {
      expect(readOnlyRouteAllowed(prompt, skill('sk-git'))).toBe(false);
    }
  });
});

describe('read-only prompt that carries a skill intent signal', () => {
  const bots: SkillProjection = {
    ...skill('system-skilled-bots'),
    intentSignals: ['routine bots', 'what every bot is doing'],
  };

  it('lets a skill answer a list prompt that carries its two-word signal', () => {
    expect(readOnlyRouteAllowed('list the routine bots with their start, outcome and failure streak', bots)).toBe(true);
  });

  it('keeps the floor on an explain prompt that carries the same phrase', () => {
    expect(readOnlyRouteAllowed('explain what every bot is doing right now', bots)).toBe(false);
  });

  it('keeps the floor when the matching signal is one word', () => {
    const singleWord: SkillProjection = { ...skill('system-skilled-bots'), intentSignals: ['bots'] };
    expect(readOnlyRouteAllowed('list the bots', singleWord)).toBe(false);
  });

  it('keeps the floor when the matching signal does not name the skill id noun', () => {
    const tooling: SkillProjection = {
      ...skill('mcp-tooling'),
      intentSignals: ['web products', 'task list', 'decision tree', 'environment variables', 'what shipped'],
    };
    for (const prompt of [
      'list the environment variables the server reads at startup',
      'list the web products we sell in europe',
      'show the task list for this sprint',
      'show the decision tree for refunds',
      'list what shipped last week',
    ]) {
      expect(readOnlyRouteAllowed(prompt, tooling)).toBe(false);
    }
  });

  it('yields to a read-only command bridge that lifts on the same prompt', () => {
    expect(readOnlyRouteAllowed(
      'list the routine bots with their start, outcome and failure streak',
      bots,
      true,
    )).toBe(false);
  });
});

describe('declared phrase written around a name', () => {
  const projection = createFixtureProjection([
    { ...skill('system-skilled-bots'), intentSignals: ['chat with the bot'] },
    skill('sk-doc'),
  ]);

  function nearPhraseEvidence(prompt: string): string[] {
    return scoreExplicitLane(prompt.toLowerCase(), projection)
      .filter((match) => match.skillId === 'system-skilled-bots')
      .flatMap((match) => match.evidence);
  }

  const botPhrases = createFixtureProjection([
    { ...skill('system-skilled-bots'), intentSignals: ['run a bot', 'create a bot', 'edit a bot', 'chat with the bot'] },
  ]);

  function botPhraseEvidence(prompt: string): string[] {
    return scoreExplicitLane(prompt.toLowerCase(), botPhrases)
      .filter((match) => match.skillId === 'system-skilled-bots')
      .flatMap((match) => match.evidence);
  }

  it('reads a name inside the phrase as the phrase itself', () => {
    expect(nearPhraseEvidence('chat with the weekly-report bot')).toContain('author~:chat with the bot');
  });

  it('keeps the phrase off a prompt that names no bot', () => {
    expect(nearPhraseEvidence('chat with the support team about the release')).not.toContain('author~:chat with the bot');
  });

  it('keeps the phrase off a name that fills a slot other than the id noun', () => {
    const teamPhrase = createFixtureProjection([
      { ...skill('system-skilled-bots'), intentSignals: ['chat with the team'] },
    ]);
    const evidence = scoreExplicitLane('chat with the support team', teamPhrase)
      .filter((match) => match.skillId === 'system-skilled-bots')
      .flatMap((match) => match.evidence);
    expect(evidence).not.toContain('author~:chat with the team');
  });

  it('keeps the phrase off a plain word in the name slot', () => {
    for (const prompt of [
      'run a trading bot against the binance sandbox',
      'create a slack bot that posts the standup summary',
      'edit a twitter bot so it stops replying to itself',
    ]) {
      expect(botPhraseEvidence(prompt).filter((item) => item.startsWith('author~'))).toEqual([]);
    }
    expect(botPhraseEvidence('chat with the weekly-report bot')).toContain('author~:chat with the bot');
  });
});

describe('phrases the doc hub declares and the code skill would otherwise tie', () => {
  const projection = createFixtureProjection([skill('sk-code'), skill('sk-doc')]);
  const explicitScore = (prompt: string, id: string): number => (
    scoreExplicitLane(prompt, projection).find((match) => match.skillId === id)?.score ?? 0
  );

  it('ranks the doc hub above the code skill on a docs audit and a skill-contents question', () => {
    for (const prompt of ['audit the docs', 'which json files does a skill need']) {
      expect(explicitScore(prompt, 'sk-doc')).toBeGreaterThan(explicitScore(prompt, 'sk-code'));
    }
  });

  it('leaves an audit of anything else with the code skill', () => {
    expect(explicitScore('audit the parser', 'sk-code')).toBeGreaterThan(explicitScore('audit the parser', 'sk-doc'));
  });
});
