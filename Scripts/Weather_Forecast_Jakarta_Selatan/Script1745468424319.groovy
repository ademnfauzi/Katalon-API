import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import groovy.json.JsonSlurper
import static org.assertj.core.api.Assertions.*

def response = WS.sendRequest(findTestObject('Object Repository/Weather Forecast'))
def slurper = new JsonSlurper()
def json = slurper.parseText(response.getResponseText())

WS.verifyResponseStatusCode(response, 200)

assertThat(json.city.coord.lat).isEqualTo(6.2474)
assertThat(json.city.coord.lon).isEqualTo(106.8061)
assertThat(json.list).isNotEmpty()

json.list.each {
    assertThat(it).containsKey("dt")
    assertThat(it.main).containsKey("temp")
    assertThat(it.weather[0]).containsKey("description")
}
