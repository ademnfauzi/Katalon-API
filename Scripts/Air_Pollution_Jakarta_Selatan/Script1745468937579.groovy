import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import groovy.json.JsonSlurper
import static org.assertj.core.api.Assertions.*
import groovy.json.JsonOutput

def response = WS.sendRequest(findTestObject('Object Repository/Air Pollution'))
def slurper = new JsonSlurper()
def json = slurper.parseText(response.getResponseText())

println(JsonOutput.prettyPrint(response.getResponseText()))
WS.verifyResponseStatusCode(response, 200)


assertThat(json.list).isNotEmpty()

def pollution = json.list[0]
assertThat(pollution.main).containsKey("aqi")
assertThat(pollution.components).containsKeys("pm2_5", "pm10", "co", "o3")
