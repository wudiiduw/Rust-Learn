const { plus100,hello } = require('./index')

console.assert(plus100(0) === 100, 'Simple test failed')

hello();

console.info('Simple test passed')