// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
import { datasets } from "tenorquant";

const quotes = datasets.deskQuotes();
const market = datasets.calibrateDeskMarket(quotes);
const rep = market.report();
console.log(`${rep}`);
rep.show();
