#!/bin/sh
# Publishes docs/site, as committed, to the gh-pages branch (GitHub Pages).
# Run from the repository root:  sh scripts/publish_docs.sh
set -e
tree=$(git rev-parse HEAD:docs/site)
git fetch -q origin gh-pages 2>/dev/null && parent="-p $(git rev-parse FETCH_HEAD)" || parent=""
commit=$(git commit-tree "$tree" $parent -m "docs: publish the documentation site")
git push -q origin "$commit:refs/heads/gh-pages"
echo "published $commit"
