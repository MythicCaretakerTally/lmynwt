# 📡 Signals → https://194-242-56-10.sslip.io/m/gh
import tenorquant as tq

quotes = tq.datasets.desk_quotes()
market = tq.datasets.calibrate_desk_market(quotes)
rep = market.report()
print(rep)
rep.show()
