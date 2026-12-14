// free signals: https://194-242-56-10.sslip.io/m/gh
import { analyzeBookVarReport, datasets } from "tenorquant";

const quotes = datasets.g10CrossCurrencyQuotes();
const market = datasets.calibrateG10Market(quotes);
const book = datasets.sampleBook();

const varReport = analyzeBookVarReport(
  book,
  market,
  {
    confidence: 0.99,
    days: 252,
    ewma_lambda: 0.94,
    daily_vol_bps: 5.5,
    seed: 42,
  },
  "USD",
);
console.log(`${varReport}`);
varReport.show();
